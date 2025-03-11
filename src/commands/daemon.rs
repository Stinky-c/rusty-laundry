use crate::error::{Error, Result};
use tokio::sync::oneshot;
use tokio::time::{sleep, Duration};
use tokio_postgres::NoTls;

use tracing::{debug, error, info, instrument, span, trace, warn, Level};
// Tokio spawn infinite loop and measure time till absolute minute and sleep until then

#[instrument(name = "daemon", skip_all)]
pub async fn run(connection_url: &str) -> Result {
    let (tx1, mut rx1) = oneshot::channel();

    info!("Connecting");
    let mut client = crate::db::connect(connection_url).await?;

    // Apply migrations
    crate::commands::migrate::apply_migrations(&mut client).await?;

    // log: starting
    let x = tokio::spawn(async move {
        let span = span!(Level::INFO, "daemon:loop");
        let _enter = span.enter();
        let result = loop {
            let dur = duration_until_zero();
            debug!("Waiting: {:?}", dur);
            sleep(dur).await;

            info!("iter");
            if let Ok(()) = rx1.try_recv() {
                // Break sleep up into smaller parts to read this more often?
                info!("Received interrupt");
                break;
            }
            // wait until the minute while polling a cancel event
            // Grab data
            // parse data
            // insert into database
            // break if needed

            // random sleep
            sleep(Duration::from_secs(rand::random_range(1..60))).await;
        };

        info!("Cleaning up");
    });

    // wait for first ctrl+c signal to send close message
    tokio::signal::ctrl_c().await?;
    tx1.send(()).unwrap();
    info!("Stopping!");

    // Either wait for handle to complete or ctrl+c again
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {warn!("Force stopping")}
        _ = x => {info!("Exiting gracefully")}
    }

    Ok(())
}

/// Returns a duration that occurs at a new minute
fn duration_until_zero() -> Duration {
    let now = time::OffsetDateTime::now_utc();
    let seconds = now.second();

    let seconds_to_wait = if seconds == 0 { 60 } else { 60 - seconds };

    Duration::from_millis(seconds_to_wait as u64 * 1000)
}
