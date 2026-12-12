use anyhow::Result;
use init_tracing_rs::LogOptions;

#[test]
fn main() -> Result<()> {
    let options = LogOptions::builder().build();
    let _guard = init_tracing_rs::init_log(options)?;

    tracing::debug!("debug");

    Ok(())
}
