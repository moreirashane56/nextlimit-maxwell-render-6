//! Windows registry read helpers for Nextlimit Maxwell Render 6.

pub const APP_KEY: &str = "Software\\Nextlimit\\Nextlimit Maxwell Render 6";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nextlimit Maxwell Render 6";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nextlimit Maxwell Render 6") },
        RegValue { name: "Version",     value: String::from("v3.9.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nextlimit Maxwell Render 6") },
        RegValue { name: "Publisher",       value: String::from("Nextlimit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nextlimit Maxwell Render 6\\uninstall.exe\"") },
    ]
}
