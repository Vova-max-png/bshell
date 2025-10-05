use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::env;

mod executor;
use executor::executor::CommandRegistry;

fn main() {
    println!("Hello, world!");
    let registry = CommandRegistry::new();

    loop {
        print_prompt();

        let input = match read_input() {
            Some(input) => input,
            None => continue
        };

        if let Err(e) = registry.execute(&input) {
            eprintln!("\x1b[31mError: {}\x1b[0m", e);
        }
    }
}

fn print_prompt() {
    print!("bshell> {}> ", std::env::current_dir().unwrap().display());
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
