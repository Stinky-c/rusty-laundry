use crate::error::Result;
use std::sync::Arc;
use tokio::sync::oneshot;
use tokio::time::{sleep, Duration};

use tracing::{debug, error, info, instrument, span, trace, Instrument, Level};

#[instrument(skip_all, name = "daemon")]
pub async fn run(args: crate::Cli) -> Result {
    // let _span = span!(Level::INFO, "daemon").entered();
    info!("Starting!");
    let (tx1, mut rx1) = oneshot::channel();

    info!("Connecting to database");
    let db = Arc::new(
        crate::orm::connect(
            args.connection_url.as_str(),
            args.verbosity.log_level_filter(),
        )
        .await?,
    );
    // Grab a pointer to move inside loop, crosses Send boundry
    let conn = db.clone();

    // Apply migrations
    crate::orm::apply_migrations(&db).await?;

    let x = tokio::spawn(
        async move {
            // Setup stuff
            trace!("Building http client");
            let mut http = crate::http::new();

            // Loop counter - overflow who?
            // max: 18,446,744,073,709,551,615
            let mut n_loop: u64 = 0;

            info!("Entering loop");
            loop {
                // Check for interrupt
                if let Ok(()) = rx1.try_recv() {
                    // Break sleep up into smaller parts to read this more often?
                    info!("Received interrupt, Stopping loop!");
                    break;
                }

                // Delay until new minute
                let dur = duration_until_zero();
                debug!("Waiting {:?}", dur);
                sleep(dur).await;

                // Do stuff

                let url = crate::http::url(args.location_id.as_str(), args.room_id.as_str());

                trace!("Logic enter");
                let v = crate::commands::logic::run_logic(&conn, &mut http, url, &n_loop).await;

                match v {
                    Ok(_) => {}
                    Err(e) => error!("{}", e),
                }

                // Increment loop
                n_loop += 1;
            }

            // Cleanup stuff
            info!("Cleaning up");
        }
        .instrument(span!(Level::INFO, "loop")),
    );

    // wait for first ctrl+c signal to send close message
    tokio::signal::ctrl_c().await?;
    tx1.send(()).unwrap(); // Ask loop to close
    info!("Received interrupt, Stopping!");

    // Either wait for handle to complete or ctrl+c again
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {error!("Force stopping")}
        _ = x => {info!("Exiting gracefully")}
    }
    // Clean everything else up
    // db.clone().close().await?;
    db.clone().close_by_ref().await?;

    Ok(())
}

/// Returns a duration that occurs at a new minute
fn duration_until_zero() -> Duration {
    let now = time::OffsetDateTime::now_utc();
    let seconds = now.second();

    let seconds_to_wait = if seconds == 0 { 60 } else { 60 - seconds };

    tokio::time::Duration::from_millis(seconds_to_wait as u64 * 1000)
}
