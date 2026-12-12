use std::time::Duration;

use anyhow::Result;
use run_script_rs::RunScriptOptions;
use run_script_rs::encoding_rs::Encoding;

#[tokio::main]
async fn main() -> Result<()> {
    let options = RunScriptOptions::builder()
        .timeout(Duration::from_secs(10))
        .build();

    let script = if cfg!(windows) {
        "Write-Host \"你好，世界\""
    } else {
        "echo \"你好，世界\""
    };

    let output = run_script_rs::run_script(script, options).await?;

    if let Some(output) = output.stdout_with_encoding(from_code_page())? {
        println!("{output}");
    }

    Ok(())
}

fn from_code_page() -> &'static Encoding {
    #[cfg(windows)]
    {
        let code_page = 936;
        codepage::to_encoding(code_page).unwrap()
    }

    #[cfg(not(windows))]
    {
        encoding_rs::UTF_8
    }
}
