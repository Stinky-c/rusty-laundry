#![allow(dead_code)]
use crate::error::{LogicError, Result};
use entity::reshall;
use sea_orm::ActiveValue::{NotSet, Set};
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
    sticker_number: i16, // 0 - u16::MAX
    license_plate: String,
    nfc_id: Uuid,
    #[serde(rename = "qrCodeId")]
    qr_code_id: String,
    controller_type: String, // ControllerType
    door_closed: bool,
    available: bool,
    mode: MachineMode,
    time_remaining: i16,
    settings: MachineSettings,
    not_available_reason: Option<NotAvailableReason>,
}
#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum MachineType {
    Washer,
    Dryer,
}

// [ in-use, temporary, offline, has-error, out-of-service--in-penalty-box, room--offline, room--not-live ]
#[derive(Debug, Clone, Copy, Deserialize)]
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
#[derive(Debug, Copy, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MachineMode {
    Idle,
    PressStart,
    Running,
    EndOfCycle,
    Error,
    Unknown,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MachineSettings {
    soil: Option<String>,
    cycle: Option<String>,
    washer_temp: Option<String>,
    dryer_temp: Option<String>,
}

impl Machine {
    pub fn to_active_model(
        &self,
        time: &time::OffsetDateTime,
    ) -> Result<reshall::ActiveModel, LogicError> {
        let json = serde_json::to_value(&self.settings).map_err(LogicError::Serde)?; // TODO: handle?

        Ok(reshall::ActiveModel {
            id: Default::default(),
            time: Set(*time),
            opaque_id: Set(self.opaque_id),
            location_id: Set(self.location_id),
            room_id: Set(self.room_id.clone()),
            nfc_id: Set(self.nfc_id),
            qr_code_id: Set(self.qr_code_id.clone()),
            license_plate: Set(self.license_plate.clone()),
            sticker_number: Set(self.sticker_number),
            r_type: Set(self.r#type.into()),
            door_closed: Set(self.door_closed),
            available: Set(self.available),
            not_available_reason: Set(self.not_available_reason.map(|reason| reason.into())),
            mode: Set(self.mode.into()),
            time_remaining: Set(Some(self.time_remaining)),
            settings: Set(json),
        })
    }
    pub fn from_model(model: reshall::Model) -> Self {
        todo!()
    }
}

impl From<reshall::Model> for Machine {
    fn from(value: reshall::Model) -> Self {
        Machine::from_model(value)
    }
}

impl Into<entity::sea_orm_active_enums::ModeType> for MachineMode {
    fn into(self) -> entity::sea_orm_active_enums::ModeType {
        use entity::sea_orm_active_enums::ModeType as M;
        match self {
            MachineMode::Idle => M::Idle,
            MachineMode::PressStart => M::PressStart,
            MachineMode::Running => M::Running,
            MachineMode::EndOfCycle => M::EndOfCycle,
            MachineMode::Error => M::Error,
            MachineMode::Unknown => M::Unknown,
        }
    }
}

impl Into<entity::sea_orm_active_enums::MachineType> for MachineType {
    fn into(self) -> entity::sea_orm_active_enums::MachineType {
        use entity::sea_orm_active_enums::MachineType as M;
        match self {
            MachineType::Washer => M::Washer,
            MachineType::Dryer => M::Dryer,
        }
    }
}
impl Into<entity::sea_orm_active_enums::NotAvailableReasonType> for NotAvailableReason {
    fn into(self) -> entity::sea_orm_active_enums::NotAvailableReasonType {
        use entity::sea_orm_active_enums::NotAvailableReasonType as M;
        match self {
            NotAvailableReason::InUse => M::InUse,
            NotAvailableReason::Temporary => M::Temporary,
            NotAvailableReason::Offline => M::Offline,
            NotAvailableReason::HasError => M::HasError,
            NotAvailableReason::OutOfService => M::OutOfService,
            NotAvailableReason::RoomOffline => M::RoomOffline,
            NotAvailableReason::RoomNotLive => M::RoomNotLive,
        }
    }
}
