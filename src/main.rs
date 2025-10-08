use std::io::{self, Write, ErrorKind};
use std::process::{Command, Stdio};
use std::env;

mod executor;
use executor::executor::CommandRegistry;
use executor::colors::*;

mod config;
use config::config::*;

fn main() {
    let config = Config::new().map_err(|e| {
        println!("{}", e);
        std::process::exit(-1);
    });

    if config.clone().unwrap().print_motd {
        println!("Welcome to bshell!");
    }

    let registry = CommandRegistry::new(config.unwrap());

    loop {
        print_prompt();

        let input = match read_input() {
            Some(input) => input,
            None => continue
        };

        if let Err(e) = registry.execute(&input) {
            eprintln!("{}Error: {}{}", RED, e, RESET);
        }
    }
}

fn print_prompt() {
    print!("{}bshell {}{}> ", YELLOW, RESET, std::env::current_dir().unwrap().display());
    io::stdout().flush().unwrap();
}

fn read_input() -> Option<String> {
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => {
            println!("exit");
            std::process::exit(0);
        },
        Ok(_) => Some(input.trim().to_string()),
        Err(_) => None
    }
}
