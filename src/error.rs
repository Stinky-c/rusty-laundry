use thiserror::Error;

pub type Result<T = (), E = Error> = std::result::Result<T, E>;
#[derive(Error, Debug)]
pub enum Error {
    #[error("Don't feel like doing anything")]
    Noop,

    #[error(transparent)]
    IoError(#[from] std::io::Error),

    #[error(transparent)]
    PostgresError(#[from] tokio_postgres::Error),

    #[error(transparent)]
    MigrationError(#[from] refinery::Error),

    #[error("Task Join error")]
    JoinError(#[from] tokio::task::JoinError),
}
