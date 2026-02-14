use rustyline::error::ReadlineError;
use rustyline::{Editor, Config, CompletionType};
use rustyline::completion::{Completer, FilenameCompleter, Pair};
use rustyline::hint::Hinter;
use rustyline::highlight::Highlighter;
use rustyline::validate::Validator;
use rustyline::Helper;
use crate::commands::execute_command;

// Helper struct for command and file completion
struct ShellHelper {
    completer: FilenameCompleter,
    commands: Vec<String>,
}

impl ShellHelper {
    fn new() -> Self {
        ShellHelper {
            completer: FilenameCompleter::new(),
            commands: vec![
                "echo".to_string(),
                "pwd".to_string(),
                "cd".to_string(),
                "ls".to_string(),
                "cat".to_string(),
                "mkdir".to_string(),
                "cp".to_string(),
                "mv".to_string(),
                "rm".to_string(),
                "exit".to_string(),
                "clear".to_string(),
                "touch".to_string(),
            ],
        }
    }
}

impl Completer for ShellHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        ctx: &rustyline::Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Pair>)> {
        // If it's the first word, complete commands
        let words: Vec<&str> = line[..pos].split_whitespace().collect();
        
        if words.is_empty() || (words.len() == 1 && !line.ends_with(' ')) {
            // Complete command names
            let prefix = words.last().unwrap_or(&"");
            let matches: Vec<Pair> = self.commands
                .iter()
                .filter(|cmd| cmd.starts_with(prefix))
                .map(|cmd| Pair {
                    display: cmd.clone(),
                    replacement: cmd.clone(),
                })
                .collect();
            
            let start = pos - prefix.len();
            Ok((start, matches))
        } else {
            // Complete file/directory names
            self.completer.complete(line, pos, ctx)
        }
    }
}

impl Hinter for ShellHelper {
    type Hint = String;
}

impl Highlighter for ShellHelper {}

impl Validator for ShellHelper {}

impl Helper for ShellHelper {}

pub struct Shell;

impl Shell {
    pub fn new() -> Self {
        Shell
    }
    
    pub fn run(&self) {

        // Configure rustyline with tab completion
        let config = Config::builder()
            .completion_type(CompletionType::List)
            .build();
        
        let helper = ShellHelper::new();
        let mut rl = Editor::with_config(config)
            .expect("Failed to create readline editor");
        rl.set_helper(Some(helper));
        
        loop {
            // Read line with prompt
            let readline = rl.readline("$ ");
            
            match readline {
                Ok(line) => {
                    // Add to history
                    let _ = rl.add_history_entry(&line);
                    
                    let mut full_input = line.trim_end().to_string();

                    // Keep reading lines while quotes are not closed
                    loop {
                        match crate::parser::parse_command(&full_input) {
                            Some(_) => break, // Command is complete
                            None => {
                                // Command is incomplete, prompt for more input
                                match rl.readline("> ") {
                                    Ok(next_line) => {
                                        full_input.push('\n');
                                        full_input.push_str(next_line.trim_end());
                                    }
                                    Err(ReadlineError::Interrupted) => {
                                        // Ctrl-C during continuation
                                        break;
                                    }
                                    Err(ReadlineError::Eof) => {
                                        // Ctrl-D during continuation
                                        println!();
                                        return;
                                    }
                                    Err(err) => {
                                        eprintln!("Error: {:?}", err);
                                        return;
                                    }
                                }
                            }
                        }
                    }

                    // Check if empty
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
                Err(ReadlineError::Interrupted) => {
                    // Ctrl-C
                    println!("^C");
                    continue;
                }
                Err(ReadlineError::Eof) => {
                    // Ctrl-D
                    println!();
                    break;
                }
                Err(err) => {
                    eprintln!("Error: {:?}", err);
                    break;
                }
            }
        }
    }
}