use serde::{ Serialize, Deserialize };
use toml;
use std::io::Write;

#[derive(Serialize, Deserialize, Debug)]
pub struct Settings {
    pub checklist_roots: Vec<String>
}
impl Settings {
    fn defaults() -> Self {
        Self { checklist_roots: vec![], }
    }
    pub fn read_settings() -> Self {
        if !std::path::Path::new("./settings.toml").exists() {
            let mut f = std::fs::File::create("settings.toml").expect("Cannot create settings file");
            write!(f, "{}", toml::to_string(&Self::defaults()).unwrap()).unwrap();
        }
        toml::from_str(&std::fs::read_to_string("./settings.toml").unwrap()).expect("Cannot parse the settings file")
    }
    pub fn write_settings(&self) {
        std::fs::OpenOptions::new().write(true).open("./settings.toml").unwrap().write(toml::to_string(self).unwrap().as_bytes()).unwrap();
    }
    pub fn validate_settings(&self) -> bool {
        for i in self.checklist_roots.iter() {
            if !std::fs::metadata(i).unwrap().is_dir() { return false }
        }
        return true
    }
}
