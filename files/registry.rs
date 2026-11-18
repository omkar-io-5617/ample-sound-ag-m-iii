//! Windows registry read helpers for Ample Sound Ag M Iii.

pub const APP_KEY: &str = "Software\\Ample\\Ample Sound Ag M Iii";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ample Sound Ag M Iii";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ample Sound Ag M Iii") },
        RegValue { name: "Version",     value: String::from("v1.7.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ample Sound Ag M Iii") },
        RegValue { name: "Publisher",       value: String::from("Ample") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ample Sound Ag M Iii\\uninstall.exe\"") },
    ]
}
