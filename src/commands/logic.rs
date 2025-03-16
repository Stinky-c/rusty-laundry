use crate::error::{LogicError, Result};
use crate::serde::Machine;
use entity::reshall;
use reqwest::StatusCode;
use sea_orm::{DatabaseConnection, DbErr, EntityTrait, InsertResult};
use tokio::time::Instant;
use tracing::{debug, error, info, instrument};

/// Handles no error logic, only propagates errors up
#[instrument(name = "logic", skip_all, fields(n=_n))]
pub async fn run_logic(
    db: &DatabaseConnection,
    http: &mut reqwest::Client,
    url: String,
    _n: &u64,
) -> Result<(), LogicError> {
    let instant = Instant::now();
    let start = time::OffsetDateTime::now_local().expect("What time is it?");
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
    let time = time::OffsetDateTime::now_local().expect("What time is it?");

    let machines: Vec<reshall::ActiveModel> = match serde_json::from_slice::<Vec<Machine>>(&bytes) {
        Ok(v) => v
            .iter()
            .map(|item| -> Result<reshall::ActiveModel, LogicError> { item.to_active_model(&time) })
            .filter_map(|r| r.map_err(|e| error!("{}", e)).ok())
            .collect(),
        Err(e) => return Err(LogicError::Serde(e)),
    };
    debug!("Machines remapped");

    reshall::Entity::insert_many(machines)
        .exec(db)
        .await
        .map_err(|e| LogicError::Db(e))?;

    info!(
        "Success! {start} @ {duration}µs",
        start = start,
        duration = instant.elapsed().as_micros(),
    );

    Ok(())
}

#[instrument(skip_all, name = "logic")]
pub async fn run(args: crate::Cli) -> Result {
    info!("Running process once!");

    debug!("Connecting to database");
    let db = crate::orm::connect(
        args.connection_url.as_str(),
        args.verbosity.log_level_filter(),
    )
    .await?;

    // Apply migrations
    crate::orm::apply_migrations(&db).await?;

    debug!("Building http client");
    let mut http = crate::http::new();
    let url = crate::http::url(args.location_id.as_str(), args.room_id.as_str());

    let n: u64 = 0;

    info!("running");
    let v = run_logic(&db, &mut http, url, &n).await;
    match v {
        Ok(_) => {}
        Err(e) => {
            error!("{}", e)
        }
    }

    info!("Shutting down");
    db.close().await?;

    Ok(())
}
