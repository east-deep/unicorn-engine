//! Windows registry read helpers for Unicorn Engine.

pub const APP_KEY: &str = "Software\\Unicorn\\Unicorn Engine";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Unicorn Engine";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Unicorn Engine") },
        RegValue { name: "Version",     value: String::from("v4.2.14") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Unicorn Engine") },
        RegValue { name: "Publisher",       value: String::from("Unicorn") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Unicorn Engine\\uninstall.exe\"") },
    ]
}
