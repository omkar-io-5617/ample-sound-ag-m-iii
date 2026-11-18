//! Minimal command-line interface for the Ample Sound Ag M Iii helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Ample Sound Ag M Iii v1.7.23 - Windows helper\n\
     \n\
     USAGE:\n\
         ample-sound-ag-m-iii-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Ample Sound Ag M Iii\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Ample Sound Ag M Iii and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
