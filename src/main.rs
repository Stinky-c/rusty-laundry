mod commands;
mod error;
mod db;

use clap::{Parser, Subcommand};
use clap_verbosity_flag::{InfoLevel, Verbosity};
use tracing::instrument::WithSubscriber;
use tracing::{debug, error, info, trace, warn, Level};
use tracing_subscriber::fmt::format::FmtSpan;


#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,

    #[command(flatten)]
    verbosity: Verbosity<InfoLevel>,

    #[arg(long = "url", short = 'c' , env)]
    /// Postgres connection URL
    // `postgresql://[user[:password]@][netloc][:port][/dbname][?param1=value1&...]`
    connection_url: String,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Starts the process as a foreground process, runs migrations if needed
    Daemon,
    /// Runs migrations only and shutsdown
    Migrate,
    /// Echos out the current config
    Echo,
}

#[tokio::main]
async fn main() -> Result<(), error::Error> {
    let args = Cli::parse();
    tracing_subscriber::fmt()
        .with_timer(tracing_subscriber::fmt::time::time())
        .with_target(false)
        .with_max_level(args.verbosity)
        .init();
    trace!("{:?}", args);

    match args.command {
        Command::Daemon => {
            info!("Starting Daemon");
            commands::daemon::run(args.connection_url.as_str()).await
        }
        Command::Migrate => {
            info!("Starting Migrate");
            commands::migrate::run(args.connection_url.as_str()).await
        }
        Command::Echo => {
            println!("{}", args.connection_url);
            Ok(())
        }
    }
}
