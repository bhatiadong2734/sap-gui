//! Windows registry read helpers for Sap Gui.

pub const APP_KEY: &str = "Software\\Sap\\Sap Gui";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sap Gui";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sap Gui") },
        RegValue { name: "Version",     value: String::from("v1.6.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sap Gui") },
        RegValue { name: "Publisher",       value: String::from("Sap") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sap Gui\\uninstall.exe\"") },
    ]
}
