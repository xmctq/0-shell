use std::env;

/// Print working directory command
pub fn execute(_args: Vec<String>) {
    match env::current_dir() {
        Ok(path) => println!("{}", path.display()),
        Err(e) => eprintln!("pwd: error getting current directory: {}", e),
    }
}