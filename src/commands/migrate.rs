use crate::error::Result;
use tracing::{info, instrument};
mod embedded {
    use refinery::embed_migrations;
    embed_migrations!("./migrations");
}

#[instrument(skip_all, name = "migrate")]
pub async fn run(conn_uri: &str) -> Result {
    info!("Starting!");
    let (mut client, close) = crate::db::connect(conn_uri).await?;
    apply_migrations(&mut client).await?;
    close.shutdown().await?;
    Ok(())
}

#[instrument(skip_all, name = "migrations")]
pub(crate) async fn apply_migrations(connection: &mut tokio_postgres::Client) -> Result {
    info!("Applying migrations");
    embedded::migrations::runner().run_async(connection).await?;
    info!("Migrations completed");
    Ok(())
}
