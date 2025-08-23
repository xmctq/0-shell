use crate::parser::parse_command;

// Module declarations for individual commands
pub mod echo;
pub mod pwd;
pub mod cd;
pub mod ls;
pub mod cat;
pub mod mkdir;
pub mod cp;
pub mod mv;
pub mod rm;

/// Main command dispatcher - routes commands to their implementations
pub fn execute_command(input: &str) {
    let (command, args) = parse_command(input);
    
    match command.as_str() {
        "echo" => echo::execute(args),
        "pwd" => pwd::execute(args),
        "cd" => cd::execute(args),
        "ls" => ls::execute(args),
        "cat" => cat::execute(args),
        "mkdir" => mkdir::execute(args),
        "cp" => cp::execute(args),
        "mv" => mv::execute(args),
        "rm" => rm::execute(args),
        _ => println!("Command '{}' not found", command),
    }
}