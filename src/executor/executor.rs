use std::{ fs, env, io::Write };
use std::path::PathBuf;
use std::collections::HashMap;

use super::colors::*;

type CommandHandler = fn(&[&str]) -> Result<(), String>;

pub struct CommandRegistry {
    commands: HashMap<&'static str, CommandHandler>
}

impl CommandRegistry {
    pub fn new() -> Self {
        let mut commands = HashMap::new();
        commands.insert("exit", Self::exit as CommandHandler);
        commands.insert("pwd", Self::print_current_directory);
        commands.insert("cd", Self::change_current_directory);
        commands.insert("ls", Self::list_files_basic);
        commands.insert("clear", Self::clear);
        commands.insert("echo", Self::echo);
        // commands.insert("version", Self::current_version);

        Self { commands }
    }

    pub fn execute(&self, input: &str) -> Result<(), String> {
        if input.is_empty() {
            return Ok(());
        }
    
        let parts: Vec<&str> = input.split_whitespace().collect();
        let command = parts[0];
        let args = &parts[1..];
    
        if let Some(handler) = self.commands.get(command) {
            handler(args)?;
        } else {
            self.execute_external_command(command, args)?;
        };

        Ok(())
    }

    fn echo(args: &[&str]) -> Result<(), String> {
        for elem in args {
            print!("{} ", elem);
        }
        println!("");
        Ok(())
    }

    fn exit(_args: &[&str]) -> Result<(), String> {
        std::process::exit(0);
    }

    fn print_current_directory(_args: &[&str]) -> Result<(), String> {
        let current_dir = env::current_dir()
            .map_err(|e| format!("pwd: {}", e))?;
        println!("{}", current_dir.display().to_string());
        Ok(())
    }
    
    fn change_current_directory(args: &[&str]) -> Result<(), String> {
        let path = args.get(0).unwrap_or(&"~");
        let path = if *path == "~" {
            std::path::PathBuf::from(env::var("HOME")
                .or_else(|_| env::var("USERPROFILE"))
                .map_err(|_| "Could not find home directory".to_string())?)
        } else {
            std::path::PathBuf::from(path)
        };

        let metadata = fs::metadata(&path)
            .map_err(|e| format!("Failed to get metadata for {}: {}", path.display(), e))?;
        
        if !metadata.is_dir() {
            return Err(format!("{} is not a directory!", path.display()));
        }
    
        std::env::set_current_dir(&path)
            .map_err(|e| format!("cd: {}: {}", path.display(), e));
        
        Ok(())
    }
    
    fn list_files_basic(_args: &[&str]) -> Result<(), String> {
        let entries = fs::read_dir(".")
            .map_err(|e| format!("Failed to read directory: {}", e))?;
        
        for entry in entries {
            let entry = entry.map_err(|e| format!("Invalid entry: {}", e))?;
            let path = entry.path();
            let name = path.file_name()
                .unwrap_or_default()
                .to_string_lossy();
            let (color, description) = get_color_by_extension(&path);
            // match extension {
            //     std::borrow::Cow::Borrowed("rs") => {
            //         color = String::from("\x1b[33m\x1b[0m");
            //         color_start = &color[0..5];
            //         color_end = &color[5..];
            //         description = "(Rust)";
            //     },
            //     _ => {}
            // }
            

            println!("{}{}{} {}{}{}", color, name, RESET, GRAY, description, RESET);
        }
        
        Ok(())
    }
    
    fn clear(_args: &[&str]) -> Result<(), String> {
        print!("\x1bc");
        std::io::stdout().flush().unwrap();
        Ok(())
    }
    
    fn execute_external_command(&self, command: &str, args: &[&str]) -> Result<(), String> {
        std::process::Command::new(command)
            .args(args)
            .spawn()
            .map_err(|e| format!("{}: {}", command, e))?
            .wait()
            .map_err(|e| format!("{}", e))?;
        Ok(())
    }
}