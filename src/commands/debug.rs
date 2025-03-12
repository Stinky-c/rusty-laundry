use crate::error::Result;
use tracing::instrument;

#[instrument(skip_all, name = "debug")]
pub async fn run(connection_url: &str) -> Result {
    let (mut _client, close) = crate::db::connect(connection_url).await?;

    // info!("{:?}", rows);

    close.shutdown().await?;
    Ok(())
}
