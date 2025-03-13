use crate::error::Result;
use std::fmt::Debug;
use tracing::{info, instrument, trace};

#[instrument(skip_all, name = "debug")]
pub async fn run(args: crate::Cli) -> Result {
    let (mut _client, close) = crate::db::connect(args.connection_url.as_str()).await?;

    trace!("Building http client");
    let http = crate::http::new();
    let url = crate::http::url(args.location_id.as_str(), args.room_id.as_str());

    info!("{}", url);

    let res = http.get(url).send().await?;
    // info!("body: {}", res.text().await?);

    close.shutdown().await?;
    Ok(())
}
