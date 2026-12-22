//! Windows registry read helpers for Arturia Eq Sitral 295.

pub const APP_KEY: &str = "Software\\Arturia\\Arturia Eq Sitral 295";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Arturia Eq Sitral 295";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Arturia Eq Sitral 295") },
        RegValue { name: "Version",     value: String::from("v4.4.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Arturia Eq Sitral 295") },
        RegValue { name: "Publisher",       value: String::from("Arturia") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Arturia Eq Sitral 295\\uninstall.exe\"") },
    ]
}
