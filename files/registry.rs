//! Windows registry read helpers for Picpick Professional 7.

pub const APP_KEY: &str = "Software\\Picpick\\Picpick Professional 7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Picpick Professional 7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Picpick Professional 7") },
        RegValue { name: "Version",     value: String::from("v2.7.0") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Picpick Professional 7") },
        RegValue { name: "Publisher",       value: String::from("Picpick") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Picpick Professional 7\\uninstall.exe\"") },
    ]
}
