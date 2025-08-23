use std::io::{self, Write};
use crate::commands::execute_command;

pub struct Shell;

impl Shell {
    pub fn new() -> Self {
        Shell
    }
    
    pub fn run(&self) {
        loop {
            print!("$ ");
            io::stdout().flush().unwrap(); // flushes stdout to ensure it displays immediately (since print! is buffered).
            
            let mut input = String::new();

            match io::stdin().read_line(&mut input) {
                // Handle EOF (Ctrl+D on Unix)
                Ok(0) => {
                    println!();
                    break;
                }
                // Successful input
                Ok(_) => {
                    // Trim whitespace. If the trimmed input is empty, skip to the next iteration.
                    let input = input.trim();
                    if input.is_empty() {
                        continue;
                    }
                    // Exit command
                    if input == "exit" {
                        break;
                    }
                    // Execute the command
                    execute_command(input);
                }
                // Handle read error
                Err(e) => {
                    eprintln!("Error reading input: {}", e);
                    break;
                }
            }
        }
    }
}