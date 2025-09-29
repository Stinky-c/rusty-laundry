mod commands;
mod error;
mod http;
mod orm;

mod serde;

use clap::{Parser, Subcommand};
use clap_verbosity_flag::{InfoLevel, Verbosity};
use tracing::{error, info};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,

    #[command(flatten)]
    verbosity: Verbosity<InfoLevel>,

    #[arg(long)]
    /// Enables json logging
    json: bool,

    #[arg(long = "url", short = 'c', env)]
    /// Postgres connection URL
    // `postgresql://[user[:password]@][netloc][:port][/dbname][?param1=value1&...]`
    pub connection_url: String,

    #[arg(long = "loc", short = 'l', env = "CSC_LOCATION_ID")]
    /// CSC location id
    pub location_id: String,

    #[arg(long = "room", short = 'r', env = "CSC_ROOM_ID")]
    /// CSC room id
    pub room_id: String,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Starts the process as a foreground process, runs migrations if needed
    Daemon,
    /// Runs migrations only and shutdown
    Migrate,
    #[cfg(debug_assertions)]
    /// Runs debug functions, debug only
    Debug,
    /// Runs the logic behind daemon once
    Logic,
    #[cfg(debug_assertions)]
    /// Parse json
    Json,
}

#[tokio::main]
async fn main() {
    let args = Cli::parse();

    let time_fmt =
        tracing_subscriber::fmt::time::LocalTime::new(time::macros::format_description!(
            "[year]-[month]-[day]T[hour]:[minute]:[second][offset_hour]:[offset_minute]"
        )); // Removes the second fraction
    let fmt = tracing_subscriber::fmt()
        .with_timer(time_fmt)
        .with_max_level(args.verbosity)
        .with_target(cfg!(debug_assertions))
        .with_line_number(cfg!(debug_assertions));

    match args.json {
        true => fmt.json().init(),
        false => fmt.compact().init(),
    }

    // Console subscriber is coolc
    // console_subscriber::init();

    let result = match args.command {
        Command::Daemon => commands::daemon::run(args).await,
        Command::Migrate => commands::migrate::run(args).await,
        Command::Logic => commands::logic::run(args).await,
        #[cfg(debug_assertions)]
        Command::Debug => commands::debug::run(args).await,
        #[cfg(debug_assertions)]
        Command::Json => commands::json::run(args).await,
    };

    match result {
        Ok(_) => {
            info!("Exited gracefully!")
        }
        Err(e) => {
            error!("{}", e);
            error!("Exited with failure");
        }
    }
}
