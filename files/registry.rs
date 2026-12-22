//! Windows registry read helpers for Stagehand.

pub const APP_KEY: &str = "Software\\Stagehand\\Stagehand";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Stagehand";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Stagehand") },
        RegValue { name: "Version",     value: String::from("v1.2.10") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Stagehand") },
        RegValue { name: "Publisher",       value: String::from("Stagehand") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Stagehand\\uninstall.exe\"") },
    ]
}
