#![allow(dead_code)]
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Machine {
    opaque_id: Uuid,
    location_id: Uuid,
    #[serde(rename = "type")]
    r#type: MachineType,
    room_id: String,
    sticker_number: u16, // 0 - u16::MAX
    license_plate: String,
    nfc_id: Uuid,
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
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum MachineType {
    Washer,
    Dryer,
}

// [ in-use, temporary, offline, has-error, out-of-service--in-penalty-box, room--offline, room--not-live ]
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
pub struct MachineSettings {
    soil: Option<String>,
    cycle: Option<String>,
    washer_temp: Option<String>,
    dryer_temp: Option<String>,
}
