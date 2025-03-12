mod commands;
mod db;
mod error;

use clap::{Parser, Subcommand};
use clap_verbosity_flag::{InfoLevel, Verbosity};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,

    #[command(flatten)]
    verbosity: Verbosity<InfoLevel>,

    #[arg(long = "url", short = 'c', env)]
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
    #[cfg(debug_assertions)]
    /// Runs debug functions, debug only
    Debug,
}

#[tokio::main]
async fn main() -> Result<(), error::Error> {
    let args = Cli::parse();
    tracing_subscriber::fmt()
        .with_timer(tracing_subscriber::fmt::time::time())
        // .with_span_events(FmtSpan::FULL)
        .with_max_level(args.verbosity)
        .with_target(cfg!(debug_assertions))
        .with_line_number(cfg!(debug_assertions))
        .init();

    // Console subscriber is cool
    // console_subscriber::init();

    match args.command {
        Command::Daemon => commands::daemon::run(args.connection_url.as_str()).await,
        Command::Migrate => commands::migrate::run(args.connection_url.as_str()).await,
        #[cfg(debug_assertions)]
        Command::Debug => commands::debug::run(args.connection_url.as_str()).await,
    }
}
