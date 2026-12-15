//! Windows registry read helpers for Otoy Octanerender For Blender.

pub const APP_KEY: &str = "Software\\Otoy\\Otoy Octanerender For Blender";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Otoy Octanerender For Blender";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Otoy Octanerender For Blender") },
        RegValue { name: "Version",     value: String::from("v1.6.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Otoy Octanerender For Blender") },
        RegValue { name: "Publisher",       value: String::from("Otoy") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Otoy Octanerender For Blender\\uninstall.exe\"") },
    ]
}
