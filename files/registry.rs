//! Windows registry read helpers for World Machine Basic.

pub const APP_KEY: &str = "Software\\World\\World Machine Basic";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\World Machine Basic";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\World Machine Basic") },
        RegValue { name: "Version",     value: String::from("v2.3.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("World Machine Basic") },
        RegValue { name: "Publisher",       value: String::from("World") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\World Machine Basic\\uninstall.exe\"") },
    ]
}
