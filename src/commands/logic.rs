use crate::db::Machine;
use crate::error::{LogicError, Result};
use reqwest::StatusCode;
use tracing::{debug, error, info, instrument};

/// Handles no error logic, only propagates errors up
#[instrument(name = "logic", skip_all, fields(n=_n))]
pub async fn run_logic(
    db: &mut tokio_postgres::Client,
    table: &str,
    http: &mut reqwest::Client,
    url: String,
    _n: &u64,
) -> Result<(), LogicError> {
    // Http logic
    let http_result = http.get(url).send().await;
    // http response may have connection issues, don't stop panic because of that
    let res = match http_result {
        Ok(v) => v,
        Err(e) => return Err(LogicError::Http(e)),
    };
    // If the response code isn't 200
    // try to get the body to log to stderr, if that doesn't work pray the error message makes sense
    if res.status() != StatusCode::OK {
        return match res.text().await {
            Ok(v) => Err(LogicError::EndPoint(v)),
            Err(e) => Err(LogicError::Http(e)),
        };
    }

    // Serde
    // Copies the underlying `.json::<T>().await` from reqwest response
    // Broke it out to handle errors better
    let bytes = match res.bytes().await {
        Ok(v) => v,
        Err(e) => return Err(LogicError::Http(e)), // reqwest body errors
    };
    let machines = match serde_json::from_slice::<Vec<Machine>>(&bytes) {
        Ok(v) => v,
        Err(e) => return Err(LogicError::Serde(e)),
    };

    // translate to database somehow

    // let res = db.query("", machines.as_slice()).await;

    info!("{:?}", machines);

    Ok(())
}

#[instrument(skip_all, name = "logic")]
pub async fn run(args: crate::Cli) -> Result {
    info!("Running process once!");

    debug!("Connecting to database");
    let (mut db, close) = crate::db::connect(args.connection_url.as_str()).await?;

    // Apply migrations
    crate::db::apply_migrations(&mut db).await?;

    debug!("Building http client");
    let mut http = crate::http::new();
    let url = crate::http::url(args.location_id.as_str(), args.room_id.as_str());

    let n: u64 = 0;

    info!("running");
    let v = run_logic(&mut db, args.table.as_str(), &mut http, url, &n).await;
    match v {
        Ok(_) => {}
        Err(e) => {
            error!("{}", e)
        }
    }

    info!("Shutting down");
    close.shutdown().await?;

    Ok(())
}
