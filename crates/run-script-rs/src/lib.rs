//! Run a shell script asynchronously and collect its process output.
//!
//! [`run_script`] selects PowerShell on Windows and `sh` on other platforms.
//! Configure a timeout and optional working directory with
//! [`RunScriptOptions`].

mod error;
mod options;
mod output;

#[cfg(feature = "encoding_rs")]
pub use encoding_rs;
use tokio::time;

pub use crate::error::Error;
pub use crate::options::RunScriptOptions;
pub use crate::output::Output;

/// Runs a script with the platform's available shell.
///
/// The function waits for the child process to finish, up to the configured
/// timeout. A completed process with a non-zero exit status is still returned
/// as an [`Output`]; inspect [`Output::success`] to determine whether it
/// succeeded.
///
/// # Errors
///
/// Returns an error if no supported shell is found, the script cannot be
/// launched, output handling fails, or the timeout expires.
pub async fn run_script<T>(script: T, options: RunScriptOptions) -> Result<Output, Error>
where
    T: AsRef<str>,
{
    time::timeout(options.timeout, imp::run_script(script, options)).await?
}

#[cfg(windows)]
mod imp {
    use std::io::Write;

    use line_ending::LineEnding;
    use tempfile::NamedTempFile;
    use tokio::process::Command;
    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

    use crate::{Error, Output, RunScriptOptions};

    pub(super) async fn run_script<T>(script: T, options: RunScriptOptions) -> Result<Output, Error>
    where
        T: AsRef<str>,
    {
        let powershell_program = find_shell(&["pwsh.exe", "powershell.exe"])?;
        let script = LineEnding::CRLF.apply(script.as_ref());

        let mut temp_file = NamedTempFile::with_suffix(".ps1")?;
        temp_file.write_all(&utf8_to_utf8_bom(script))?;
        let temp_path = temp_file.into_temp_path();

        let working_directory = if let Some(working_directory) = options.working_directory {
            working_directory
                .to_str()
                .expect("the working directory is not in valid UTF-8")
                .to_string()
        } else {
            String::from(".")
        };

        let output = Command::new(powershell_program)
            .args([
                "-ExecutionPolicy",
                "ByPass",
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-WorkingDirectory",
                working_directory.as_str(),
                "-File",
                temp_path.to_str().unwrap(),
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .await?;

        Ok(Output::new(output))
    }

    fn find_shell(programs: &[&'static str]) -> Result<&'static str, Error> {
        for program in programs {
            if which::which(program).is_ok() {
                return Ok(program);
            }
        }

        Err(Error::ShellNotFound)
    }

    fn utf8_to_utf8_bom<T>(script: T) -> Vec<u8>
    where
        T: AsRef<str>,
    {
        let mut output = Vec::with_capacity(script.as_ref().len() + 3);
        output.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
        output.extend_from_slice(script.as_ref().as_bytes());
        output
    }
}

#[cfg(not(windows))]
mod imp {
    use std::io::Write;
    use std::path::PathBuf;

    use line_ending::LineEnding;
    use tempfile::NamedTempFile;
    use tokio::process::Command;

    use crate::{Error, Output, RunScriptOptions};

    pub(super) async fn run_script<T>(script: T, options: RunScriptOptions) -> Result<Output, Error>
    where
        T: AsRef<str>,
    {
        let mut script = LineEnding::LF.apply(script.as_ref());

        if let Some(working_directory) = options.working_directory {
            script = modify_script(script, working_directory);
        }

        let mut temp_file = NamedTempFile::with_suffix(".sh")?;
        temp_file.write_all(script.as_bytes())?;
        let temp_path = temp_file.into_temp_path();

        let output = Command::new("sh").arg(&temp_path).output().await?;

        Ok(Output::new(output))
    }

    fn modify_script<T>(script: T, working_directory: PathBuf) -> String
    where
        T: AsRef<str>,
    {
        let mut script_lines: Vec<String> = script
            .as_ref()
            .trim()
            .split("\n")
            .map(|string| string.to_string())
            .collect();

        let insert_index = if !script_lines.is_empty() && script_lines[0].starts_with("#!") {
            1
        } else {
            0
        };

        script_lines.insert(
            insert_index,
            format!(
                "cd {}",
                working_directory
                    .to_str()
                    .expect("the working directory is not in valid UTF-8")
            ),
        );

        script_lines.join("\n")
    }
}
