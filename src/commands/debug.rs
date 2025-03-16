use crate::error::{Error, LogicError, Result};
use crate::serde::Machine;
use entity::reshall;
use reqwest::StatusCode;
use sea_orm::EntityTrait;
use tracing::{error, info, instrument, trace};

#[instrument(skip_all, name = "debug")]
pub async fn run(args: crate::Cli) -> Result {
    info!("Starting!");
    let db = crate::orm::connect(
        args.connection_url.as_str(),
        args.verbosity.log_level_filter(),
    )
    .await?;

    crate::orm::apply_migrations(&db).await?;

    trace!("Building http client");
    let http = crate::http::new();
    let url = crate::http::url(args.location_id.as_str(), args.room_id.as_str());

    // info!("{}", url);

    let res = http.get(url).send().await?;
    let models = if res.status() != StatusCode::OK {
        let e = LogicError::EndPoint(res.text().await?);
        error!("{}", e);
        return Err(Error::Logic(e));
    } else {
        let machines = res.json::<Vec<Machine>>().await?;
        let time = time::OffsetDateTime::now_local().expect("What time is it?");
        let machines_mapped: Vec<reshall::ActiveModel> = machines
            .iter()
            .map(|item| -> Result<reshall::ActiveModel, LogicError> { item.to_active_model(&time) })
            .filter_map(|r| r.map_err(|e| error!("{}", e)).ok())
            .collect();
        machines_mapped
    };

    info!("Inserting to database");

    reshall::Entity::insert_many(models).exec(&db).await?;

    db.close().await?;
    Ok(())
}
