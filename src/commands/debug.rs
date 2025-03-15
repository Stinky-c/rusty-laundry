use crate::error::{Error, Result};
use crate::serde::Machine;
use reqwest::StatusCode;
use tracing::{error, info, instrument, trace};

#[instrument(skip_all, name = "debug")]
pub async fn run(args: crate::Cli) -> Result {
    info!("Starting!");
    let db = crate::orm::connect(
        args.connection_url.as_str(),
        args.verbosity.log_level_filter(),
    )
    .await?;
    let (mut _client, close) = crate::db::connect(args.connection_url.as_str()).await?;

    trace!("Building http client");
    let http = crate::http::new();
    let url = crate::http::url(args.location_id.as_str(), args.room_id.as_str());

    info!("{}", url);

    let res = http.get(url).send().await?;
    if res.status() != StatusCode::OK {
        let e = Error::EndPoint(res.text().await?);
        error!("{}", e);
        return Err(e);
    } else {
        info!("{:?}", res.json::<Vec<Machine>>().await?);
    }

    close.shutdown().await?;
    db.close().await?;
    Ok(())
}
