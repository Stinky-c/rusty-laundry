use thiserror::Error;

pub type Result<T = (), E = Error> = std::result::Result<T, E>;
#[derive(Error, Debug)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    SeaOrm(#[from] sea_orm::DbErr),

    #[error(transparent)]
    Postgres(#[from] tokio_postgres::Error),

    #[error(transparent)]
    Migration(#[from] refinery::Error),

    #[error("Task Join error")]
    Join(#[from] tokio::task::JoinError),

    #[error(transparent)]
    Http(#[from] reqwest::Error),

    #[error("CSC error: {0}")]
    EndPoint(String),
}

#[derive(Error, Debug)]
pub enum LogicError {
    // reqwest makes errors so weird
    #[error(transparent)]
    Http(#[from] reqwest::Error),

    #[error("CSC error: {0}")]
    EndPoint(String),

    #[error("Serde error: {class:?} at {line}:{column}", class = .0.classify(), line = .0.line(), column = .0.column())]
    Serde(serde_json::Error),

    #[error(transparent)]
    Db(sea_orm::DbErr),
}
