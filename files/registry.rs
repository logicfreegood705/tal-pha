//! Windows registry read helpers for Tal Pha.

pub const APP_KEY: &str = "Software\\Tal\\Tal Pha";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tal Pha";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tal Pha") },
        RegValue { name: "Version",     value: String::from("v2.8.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tal Pha") },
        RegValue { name: "Publisher",       value: String::from("Tal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tal Pha\\uninstall.exe\"") },
    ]
}
