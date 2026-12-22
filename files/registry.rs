//! Windows registry read helpers for Block Goose.

pub const APP_KEY: &str = "Software\\Block\\Block Goose";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Block Goose";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Block Goose") },
        RegValue { name: "Version",     value: String::from("v4.3.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Block Goose") },
        RegValue { name: "Publisher",       value: String::from("Block") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Block Goose\\uninstall.exe\"") },
    ]
}
