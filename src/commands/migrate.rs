use crate::db;
use crate::error::Result;
use tracing::{info, instrument};

#[instrument(skip_all, name = "migrate")]
pub async fn run(args: crate::Cli) -> Result {
    info!("Starting!");
    let (mut client, close) = db::connect(args.connection_url.as_str()).await?;
    db::apply_migrations(&mut client).await?;
    close.shutdown().await?;
    Ok(())
}
