use std::time::Duration;

use anyhow::Result;
use run_script_rs::RunScriptOptions;

#[tokio::test]
async fn run_script() -> Result<()> {
    let options = RunScriptOptions::builder()
        .timeout(Duration::from_secs(10))
        .build();
    run_script_rs::run_script("ls", options).await?;

    Ok(())
}
