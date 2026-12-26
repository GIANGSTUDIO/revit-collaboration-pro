//! Windows registry read helpers for Revit Collaboration Pro.

pub const APP_KEY: &str = "Software\\Revit\\Revit Collaboration Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Revit Collaboration Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Revit Collaboration Pro") },
        RegValue { name: "Version",     value: String::from("v2.1.19") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Revit Collaboration Pro") },
        RegValue { name: "Publisher",       value: String::from("Revit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Revit Collaboration Pro\\uninstall.exe\"") },
    ]
}
