use crate::error::Result;
use tracing::{info, instrument};
mod embedded {
    use refinery::embed_migrations;
    embed_migrations!("./migrations");
}
pub async fn run(conn_uri: &str) -> Result {
    let mut client = crate::db::connect(conn_uri).await?;
    apply_migrations(&mut client).await?;
    Ok(())
}

#[instrument(skip_all)]
pub(crate) async fn apply_migrations(connection: &mut tokio_postgres::Client) -> Result {
    info!("Applying migrations");
    embedded::migrations::runner().run_async(connection).await?;
    info!("Migrations applied");
    Ok(())
}
