//! Windows registry read helpers for Apowersoft Mobile Transfer Pro.

pub const APP_KEY: &str = "Software\\Apowersoft\\Apowersoft Mobile Transfer Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Apowersoft Mobile Transfer Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Apowersoft Mobile Transfer Pro") },
        RegValue { name: "Version",     value: String::from("v2.3.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Apowersoft Mobile Transfer Pro") },
        RegValue { name: "Publisher",       value: String::from("Apowersoft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Apowersoft Mobile Transfer Pro\\uninstall.exe\"") },
    ]
}
