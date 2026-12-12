use anyhow::Result;
use clap::Parser;
use init_tracing_rs::{LogOptions, Verbosity};
use tracing::instrument;

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    verbosity: Verbosity,
}

#[instrument(ret)]
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Cli::parse();
    let options = LogOptions::builder()
        .verbose(args.verbosity)
        .file_layer(true)
        .build();

    let _guard = init_tracing_rs::init_log(options)?;

    tracing::trace!("trace");
    tracing::debug!("debug");
    tracing::info!("info");
    tracing::warn!("warn");
    tracing::error!("error");

    println!("{}", add(1, 2));

    Ok(())
}
