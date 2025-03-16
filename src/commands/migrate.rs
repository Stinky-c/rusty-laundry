use crate::error::Result;
use tracing::{info, instrument};

#[instrument(skip_all, name = "migrate")]
pub async fn run(args: crate::Cli) -> Result {
    info!("Starting!");
    let db = crate::orm::connect(
        args.connection_url.as_str(),
        args.verbosity.log_level_filter(),
    )
    .await?;
    crate::orm::apply_migrations(&db).await?;
    db.close().await?;
    Ok(())
}
