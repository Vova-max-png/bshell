use serde::{ Deserialize, Serialize };
use std::fs;
use std::io::ErrorKind;

use crate::executor::colors::*;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Config {
    pub files_extension_highligthing: bool,
    pub print_motd: bool
}

impl Config {
    pub fn new() -> Result<Self, String> {
        let file = match fs::read_to_string("config.json") {
            Ok(f) => f,
            Err(e) => {
                if e.kind() == std::io::ErrorKind::NotFound {
                    println!("{}Config file not found, creating default one...{}", YELLOW, RESET);
                    Self::create_new_cofig_file()?;
                    fs::read_to_string("config.json").map_err(|e| {
                        format!("{}Failed to read config file after creation: {}{}", RED, e, RESET)
                    })?
                } else {
                    return Err(format!("Failed to read config file: {}", e));
                }
            }
        };

        let config: Self = match serde_json::from_str(&file) {
            Ok(c) => c,
            Err(e) => return Err(format!("{}Invalid config file format!{}", RED, RESET))
        };

        Ok(config)
    }

    fn create_new_cofig_file() -> Result<(), String> {
        let config_instance = serde_json::to_string(&Self {
            files_extension_highligthing: false,
            print_motd: true
        }).unwrap();
        let file = fs::write("config.json", config_instance);
        Ok(())
    }
}