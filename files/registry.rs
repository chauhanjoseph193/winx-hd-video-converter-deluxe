//! Windows registry read helpers for Winx Hd Video Converter Deluxe.

pub const APP_KEY: &str = "Software\\Winx\\Winx Hd Video Converter Deluxe";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Winx Hd Video Converter Deluxe";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Winx Hd Video Converter Deluxe") },
        RegValue { name: "Version",     value: String::from("v1.0.28") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Winx Hd Video Converter Deluxe") },
        RegValue { name: "Publisher",       value: String::from("Winx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Winx Hd Video Converter Deluxe\\uninstall.exe\"") },
    ]
}
