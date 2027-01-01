#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod ui;

use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(e) = ui::run_gui() {
        eprintln!("GUI error: {e}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
