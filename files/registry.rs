//! Windows registry read helpers for Oneplus Smart Switch.

pub const APP_KEY: &str = "Software\\Oneplus\\Oneplus Smart Switch";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Oneplus Smart Switch";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Oneplus Smart Switch") },
        RegValue { name: "Version",     value: String::from("v4.2.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Oneplus Smart Switch") },
        RegValue { name: "Publisher",       value: String::from("Oneplus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Oneplus Smart Switch\\uninstall.exe\"") },
    ]
}
