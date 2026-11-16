//! Windows registry read helpers for Stellar Splitter For Outlook 5.

pub const APP_KEY: &str = "Software\\Stellar\\Stellar Splitter For Outlook 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Stellar Splitter For Outlook 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Stellar Splitter For Outlook 5") },
        RegValue { name: "Version",     value: String::from("v2.0.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Stellar Splitter For Outlook 5") },
        RegValue { name: "Publisher",       value: String::from("Stellar") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Stellar Splitter For Outlook 5\\uninstall.exe\"") },
    ]
}
