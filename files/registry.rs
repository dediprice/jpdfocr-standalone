//! Windows registry read helpers for Jpdfocr Standalone.

pub const APP_KEY: &str = "Software\\Jpdfocr\\Jpdfocr Standalone";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Jpdfocr Standalone";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Jpdfocr Standalone") },
        RegValue { name: "Version",     value: String::from("v2.2.1") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Jpdfocr Standalone") },
        RegValue { name: "Publisher",       value: String::from("Jpdfocr") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Jpdfocr Standalone\\uninstall.exe\"") },
    ]
}
