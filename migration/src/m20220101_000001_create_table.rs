use sea_orm::{EnumIter, Iterable};
use sea_orm_migration::{
    prelude::{extension::postgres::Type, *},
    schema::*,
};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // MachineType enum
        manager
            .create_type(
                Type::create()
                    .as_enum(MachineType)
                    .values(MachineVariants::iter())
                    .to_owned(),
            )
            .await?;
        // MachineMode enum
        manager
            .create_type(
                Type::create()
                    .as_enum(ModeType)
                    .values(ModeVariants::iter())
                    .to_owned(),
            )
            .await?;

        // NotAvailableReason enum
        manager
            .create_type(
                Type::create()
                    .as_enum(NotAvailableReasonType)
                    .values(NotAvailableReasonVariants::iter())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Reshall::Table)
                    .if_not_exists()
                    .col(pk_auto(Reshall::Id)) // Dont want to handle IDs myself
                    .col(timestamp_with_time_zone(Reshall::Time))
                    .col(uuid(Reshall::OpaqueId))
                    .col(uuid(Reshall::LocationId))
                    .col(char_len(Reshall::RoomId, 11))
                    .col(uuid(Reshall::NFCId))
                    .col(char_len(Reshall::QrCodeId, 5))
                    .col(char_len(Reshall::LicensePlate, 7))
                    .col(small_integer(Reshall::StickerNumber))
                    .col(enumeration(
                        Reshall::Type,
                        MachineType,
                        MachineVariants::iter(),
                    ))
                    .col(boolean(Reshall::DoorClosed))
                    .col(boolean(Reshall::Available))
                    .col(enumeration_null(
                        Reshall::NotAvailableReason,
                        NotAvailableReasonType,
                        NotAvailableReasonVariants::iter(),
                    ))
                    .col(enumeration(Reshall::Mode, ModeType, ModeVariants::iter()))
                    .col(small_integer_null(Reshall::TimeRemaining))
                    .col(json_binary(Reshall::Settings))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Drop all enums
        manager
            .drop_table(Table::drop().table(Reshall::Table).to_owned())
            .await?;

        manager
            .drop_type(
                Type::drop()
                    .names([
                        SeaRc::new(MachineType) as DynIden,
                        SeaRc::new(ModeType) as DynIden,
                        SeaRc::new(NotAvailableReasonType) as DynIden,
                    ])
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum Reshall {
    Table,
    Id,
    Time,
    OpaqueId,
    LocationId,
    RoomId,
    NFCId,
    QrCodeId,
    LicensePlate,
    StickerNumber,
    r#Type,
    DoorClosed,
    Available,
    NotAvailableReason,
    Mode,
    TimeRemaining,
    Settings,
}

#[derive(DeriveIden)]
struct MachineType;

#[derive(DeriveIden, EnumIter)]
enum MachineVariants {
    Washer,
    Dryer,
}

#[derive(DeriveIden)]
struct NotAvailableReasonType;

// in-use, temporary, offline, has-error, out-of-service--in-penalty-box, room--offline, room--not-live
#[derive(DeriveIden, EnumIter)]
enum NotAvailableReasonVariants {
    InUse,
    Temporary,
    Offline,
    HasError,
    OutOfService,
    RoomOffline,
    RoomNotLive,
}

#[derive(DeriveIden)]
struct ModeType;

#[derive(DeriveIden, EnumIter)]
enum ModeVariants {
    Idle,
    PressStart,
    Running,
    EndOfCycle,
    Error,
    Unknown,
}
