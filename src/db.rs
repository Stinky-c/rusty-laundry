use crate::error::Result;
use std::error::Error;
use tokio_postgres::tls::NoTlsStream;
use tokio_postgres::{Client, Connection, NoTls, Socket};
use tracing::{error, info, instrument, span, Level};

/// Handles connection and spawning a thread to run the connection
#[instrument(name = "database", skip_all)]
pub async fn connect(connection_url: &str) -> Result<Client> {
    let (client, conn) = tokio_postgres::connect(connection_url, NoTls).await?;

    tokio::spawn(async move {
        let span = span!(Level::INFO, "connect");
        let _enter = span.enter();
        // Spawn a thread to handle postgres connection
        if let Err(e) = conn.await {
            error!("Database error: {}", e);
        }
        error!("Database connection closed");
        // Close on  error
    });

    Ok(client)
}
