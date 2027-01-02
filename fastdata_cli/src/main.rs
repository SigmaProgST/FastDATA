//! FastDATA command line: argument dispatch only.
mod commands;
mod ui;

use fastdata::Result;
use std::{env, process::ExitCode};

/// Runs the CLI and reports any error on stderr with exit code 1.
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            ui::error(&error.to_string());
            ExitCode::FAILURE
        }
    }
}

/// Dispatches the command line to its command.
/// - Returns: `Result<()>` (`Ok(())` after the selected command completes).
/// - Panics/Errors: Returns an error for unknown commands, or propagates the command's error.
fn run() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    match args.as_slice() {
        [] | ["help"] => commands::help(),
        ["init"] => commands::init(),
        ["config"] => commands::config(),
        ["models"] => commands::models(),
        ["migrate", "make"] => commands::migrate_make(),
        // `fastdata migrate` on its own means `migrate up`.
        ["migrate"] | ["migrate", "up"] => commands::migrate_up(),
        ["migrate", "verify"] => commands::migrate_verify(),
        _ => Err(format!(
            "comando desconocido: {} (usa `fastdata help`)",
            args.join(" ")
        )
        .into()),
    }
}
