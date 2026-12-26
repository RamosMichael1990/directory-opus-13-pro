//! Windows registry read helpers for Directory Opus 13 Pro.

pub const APP_KEY: &str = "Software\\Directory\\Directory Opus 13 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Directory Opus 13 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Directory Opus 13 Pro") },
        RegValue { name: "Version",     value: String::from("v4.8.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Directory Opus 13 Pro") },
        RegValue { name: "Publisher",       value: String::from("Directory") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Directory Opus 13 Pro\\uninstall.exe\"") },
    ]
}
