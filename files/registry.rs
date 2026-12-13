//! Windows registry read helpers for Videocopilot Orb.

pub const APP_KEY: &str = "Software\\Videocopilot\\Videocopilot Orb";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Videocopilot Orb";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Videocopilot Orb") },
        RegValue { name: "Version",     value: String::from("v2.7.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Videocopilot Orb") },
        RegValue { name: "Publisher",       value: String::from("Videocopilot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Videocopilot Orb\\uninstall.exe\"") },
    ]
}
