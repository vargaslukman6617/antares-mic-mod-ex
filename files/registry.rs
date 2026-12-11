//! Windows registry read helpers for Antares Mic Mod Ex.

pub const APP_KEY: &str = "Software\\Antares\\Antares Mic Mod Ex";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Antares Mic Mod Ex";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Antares Mic Mod Ex") },
        RegValue { name: "Version",     value: String::from("v2.8.9") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Antares Mic Mod Ex") },
        RegValue { name: "Publisher",       value: String::from("Antares") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Antares Mic Mod Ex\\uninstall.exe\"") },
    ]
}
