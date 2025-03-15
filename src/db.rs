use crate::error::Result;
use tokio::sync::oneshot;
use tokio::sync::oneshot::Sender;
use tokio::task::JoinHandle;
use tokio_postgres::{Client, NoTls};
use tracing::{error, info, instrument, span, trace, Instrument, Level};

/// Handles connection and spawning a thread to run the connection,
#[instrument(name = "database", skip_all)]
#[deprecated]
pub async fn connect(connection_url: &str) -> Result<(Client, Helper)> {
    let (client, conn) = tokio_postgres::connect(connection_url, NoTls).await?;

    let (tx, rx) = oneshot::channel::<()>();

    // Spawn a thread to handle postgres connection
    let task = tokio::spawn(
        async move {
            info!("Connecting");

            tokio::select! {
                // Run connection until error is received
                e = conn => {
                    if let Err(err) = e {
                        error!("Database error: {}", err);
                    }
                }
                // Close if message is received
                _ = rx => {
                    info!("Connection interrupt received, Closing database connection");
                }
            }
            info!("Database connection closed");
        }
        .instrument(span!(Level::INFO, "connection")),
    );

    Ok((
        client,
        Helper {
            sender: tx,
            handle: task,
        },
    ))
}

pub struct Helper {
    sender: Sender<()>,
    handle: JoinHandle<()>,
}

impl Helper {
    #[instrument(skip_all)]
    pub async fn shutdown(self) -> Result<()> {
        self.sender.send(()).unwrap();
        trace!("Shutdown message sent");
        self.handle.await?;
        trace!("Database thread stopped");
        Ok(())
    }
}

mod embedded {
    use refinery::embed_migrations;
    embed_migrations!("./migrations");
}
#[instrument(skip_all, name = "migrations")]
pub(crate) async fn apply_migrations(connection: &mut Client) -> Result {
    info!("Applying migrations");
    embedded::migrations::runner().run_async(connection).await?;
    info!("Migrations completed");
    Ok(())
}

// TODO: must match database schema
// Schema https://web.archive.org/web/20240120071238/https://mycscgo.com/api/v1/docs/static/index.html








