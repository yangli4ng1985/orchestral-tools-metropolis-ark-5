//! Windows registry read helpers for Orchestral Tools Metropolis Ark 5.

pub const APP_KEY: &str = "Software\\Orchestral\\Orchestral Tools Metropolis Ark 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Orchestral Tools Metropolis Ark 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Orchestral Tools Metropolis Ark 5") },
        RegValue { name: "Version",     value: String::from("v3.4.20") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Orchestral Tools Metropolis Ark 5") },
        RegValue { name: "Publisher",       value: String::from("Orchestral") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Orchestral Tools Metropolis Ark 5\\uninstall.exe\"") },
    ]
}
