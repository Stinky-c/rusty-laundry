use thiserror::Error;

pub type Result<T = (), E = Error> = std::result::Result<T, E>;
#[derive(Error, Debug)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Postgres(#[from] tokio_postgres::Error),

    #[error(transparent)]
    Migration(#[from] refinery::Error),

    #[error("Task Join error")]
    Join(#[from] tokio::task::JoinError),

    #[error(transparent)]
    Http(#[from] reqwest::Error),
}
