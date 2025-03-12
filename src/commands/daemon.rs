use crate::error::Result;
use tokio::sync::oneshot;
use tokio::time::{sleep, Duration};

use tracing::{error, info, span, Instrument, Level};

// const MINUTES_PER_DAY: i32 = 1440;

// Tokio spawn infinite loop and measure time till absolute minute and sleep until then

pub async fn run(connection_url: &str) -> Result {
    let _span = span!(Level::INFO, "daemon").entered();
    info!("Starting!");
    let (tx1, mut rx1) = oneshot::channel();

    info!("Connecting to database");
    let (mut client, close) = crate::db::connect(connection_url).await?;

    // Apply migrations
    crate::commands::migrate::apply_migrations(&mut client).await?;

    // Create span for task, but don't enter it
    let x = tokio::spawn(
        async move {
            // Setup stuff
            loop {
                // Check for interrupt
                if let Ok(()) = rx1.try_recv() {
                    // Break sleep up into smaller parts to read this more often?
                    info!("Received interrupt, Stopping loop!");
                    break;
                }

                // Delay until new minute
                let dur = duration_until_zero();
                info!("Waiting {:?}", dur);
                sleep(dur).await;

                // Do stuff
                info!("iter");
                let rows = client.query("\\dx", &[]).await;
                if let Err(err) = rows {
                    error!(?err);
                    continue;
                }

                // wait until the minute while polling a cancel event
                // Grab data
                // parse data
                // insert into database
                // break if needed

                // random sleep for testing
                #[cfg(debug_assertions)]
                sleep(Duration::from_secs(rand::random_range(1..60))).await;
            }

            // Cleanup stuff
            info!("Cleaning up");
        }
        // hack? span inside task was dropped, force the task to use loop_span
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
    close.shutdown().await?;

    Ok(())
}

/// Returns a duration that occurs at a new minute
fn duration_until_zero() -> Duration {
    let now = time::OffsetDateTime::now_utc();
    let seconds = now.second();

    let seconds_to_wait = if seconds == 0 { 60 } else { 60 - seconds };

    tokio::time::Duration::from_millis(seconds_to_wait as u64 * 1000)
}
