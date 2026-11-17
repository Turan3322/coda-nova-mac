//! Windows registry read helpers for Coda Nova Mac.

pub const APP_KEY: &str = "Software\\Coda\\Coda Nova Mac";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Coda Nova Mac";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Coda Nova Mac") },
        RegValue { name: "Version",     value: String::from("v4.2.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Coda Nova Mac") },
        RegValue { name: "Publisher",       value: String::from("Coda") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Coda Nova Mac\\uninstall.exe\"") },
    ]
}
