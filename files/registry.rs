//! Windows registry read helpers for Autodesk Flow Production Tracking.

pub const APP_KEY: &str = "Software\\Autodesk\\Autodesk Flow Production Tracking";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Autodesk Flow Production Tracking";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Autodesk Flow Production Tracking") },
        RegValue { name: "Version",     value: String::from("v2.9.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Autodesk Flow Production Tracking") },
        RegValue { name: "Publisher",       value: String::from("Autodesk") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Autodesk Flow Production Tracking\\uninstall.exe\"") },
    ]
}
