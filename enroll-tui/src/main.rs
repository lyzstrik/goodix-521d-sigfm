#![deny(warnings)]

mod app;
mod cli;
mod dbus;
mod fingerprint;
mod tui;
mod ui;

use std::process::ExitCode;

use cli::{help_text, CliAction, CliArgs, VERSION};

fn main() -> ExitCode {
    let args = match CliArgs::parse() {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("Error: {msg}");
            return ExitCode::from(2);
        }
    };

    match args.action {
        CliAction::Help => {
            print!("{}", help_text());
            ExitCode::SUCCESS
        }
        CliAction::Version => {
            println!("goodix521d-enroll {VERSION}");
            ExitCode::SUCCESS
        }
        CliAction::Run => match app::run(&args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(msg) => {
                eprintln!("Error: {msg}");
                ExitCode::FAILURE
            }
        },
    }
}
