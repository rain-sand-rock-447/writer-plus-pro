//! Windows registry read helpers for Writer Plus Pro.

pub const APP_KEY: &str = "Software\\Writer\\Writer Plus Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Writer Plus Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Writer Plus Pro") },
        RegValue { name: "Version",     value: String::from("v4.8.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Writer Plus Pro") },
        RegValue { name: "Publisher",       value: String::from("Writer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Writer Plus Pro\\uninstall.exe\"") },
    ]
}
