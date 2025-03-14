use crate::error::Result;
use serde::Deserialize;
use std::error::Error;
use tokio::sync::oneshot;
use tokio::sync::oneshot::Sender;
use tokio::task::JoinHandle;
use tokio_postgres::types::private::BytesMut;
use tokio_postgres::types::{IsNull, ToSql, Type};
use tokio_postgres::{Client, NoTls};
use tracing::{error, info, instrument, span, trace, Instrument, Level};

/// Handles connection and spawning a thread to run the connection,
#[instrument(name = "database", skip_all)]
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
#[derive(Debug, Deserialize)]
pub struct MachineSettings {
    soil: Option<String>,
    cycle: Option<String>,
    washer_temp: Option<String>,
    dryer_temp: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MachineMode {
    Idle,
    PressStart,
    Running,
    EndOfCycle,
    Error,
    Unknown,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MachineType {
    Washer,
    Dryer,
}

#[derive(Debug, Deserialize)]
pub enum ControllerType {
    ACA,
    Unknown(String),
}
#[derive(Debug, Deserialize)]
pub enum NotAvailableReason {
    #[serde(rename = "in-use")]
    InUse,
    #[serde(rename = "temporary")]
    Temporary,
    #[serde(rename = "offline")]
    Offline,
    #[serde(rename = "has-error")]
    HasError,
    #[serde(rename = "out-of-service--in-penalty-box")]
    OutOfService,
    #[serde(rename = "room--offline")]
    RoomOffline,
    #[serde(rename = "room--not-live")]
    RoomNotLive,
}

// [ in-use, temporary, offline, has-error, out-of-service--in-penalty-box, room--offline, room--not-live ]

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Machine {
    // time
    opaque_id: String,
    #[serde(rename = "type")]
    r#type: MachineType,
    location_id: String,
    room_id: String,
    sticker_number: u16, // 0 - u16::MAX
    license_plate: String,
    nfc_id: String,
    #[serde(rename = "qrCodeId")]
    qr_code_id: String,
    controller_type: String, // ControllerType
    door_closed: bool,
    available: bool,
    mode: MachineMode,
    time_remaining: u64,
    settings: MachineSettings,
    not_available_reason: Option<NotAvailableReason>,
}

