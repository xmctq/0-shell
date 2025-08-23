/// Parses command line input into command name and arguments
pub fn parse_command(input: &str) -> (String, Vec<String>) {
    let parts: Vec<&str> = input.split_whitespace().collect();
    
    if parts.is_empty() {
        return (String::new(), Vec::new());
    }
    
    // Convert the first part (command) to String and the rest (arguments) to Vec<String>
    let command = parts[0].to_string();
    let args = parts[1..].iter().map(|&s| s.to_string()).collect();
    
    (command, args)
}