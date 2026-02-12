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

                    let mut full_input = input.trim_end().to_string();

                    // keep reading lines while qoutes are not closed
                    loop {
                        match crate::parser::parse_command(&full_input) {
                            Some(_) => break, // Command is complete, exit the loop
                            None => {
                                // Command is incomplete, prompt for more input
                                print!("> ");
                                io::stdout().flush().unwrap();
                                let mut next_line = String::new();
                                match io::stdin().read_line(&mut next_line) {
                                    Ok(0) => {
                                        println!();
                                        return;
                                    }
                                    Ok(_) => {
                                        full_input.push_str("\n");
                                        full_input.push_str(next_line.trim_end());
                                    }
                                    Err(e) => {
                                        eprintln!("Error reading input: {}", e);
                                        return;
                                    }
                                }
                            }
                        }
                    }

                    // Trim whitespace. If the trimmed input is empty, skip to the next iteration.
                    if full_input.trim().is_empty() {
                        continue;
                    }

                    // Exit command
                    if full_input.trim() == "exit" {
                        break;
                    }
                    
                    // Execute the command
                    execute_command(&full_input);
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