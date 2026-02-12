/// Parses command line input into command name and arguments
pub fn parse_command(input: &str) -> Option<(String, Vec<String>)> {
    let parts = parse_args(input)?;
    
    if parts.is_empty() {
        return Some((String::new(), Vec::new()));
    }
    
    let command = parts[0].clone();
    let args = parts[1..].to_vec();
    
    Some((command, args))
}

/// Parse arguments respecting quotes (both single and double)
fn parse_args(input: &str) -> Option<Vec<String>> {
    let mut args = Vec::new();
    let mut current_arg = String::new();
    let mut in_single_quote = false;
    let mut in_double_quote = false;
    let mut chars = input.chars().peekable();
    
    while let Some(ch) = chars.next() {
        match ch {
            '\'' if !in_double_quote => {
                in_single_quote = !in_single_quote;
            }
            '"' if !in_single_quote => {
                in_double_quote = !in_double_quote;
            }
            ' ' | '\t' if !in_single_quote && !in_double_quote => {
                if !current_arg.is_empty() {
                    args.push(current_arg.clone());
                    current_arg.clear();
                }
            }
            _ => {
                current_arg.push(ch);
            }
        }
    }
    
    // If quotes weren't closed, return None to indicate continuation needed
    if in_single_quote || in_double_quote {
        return  None;
    }

    // Push the last argument if any
    if !current_arg.is_empty() {
        args.push(current_arg);
    }
    
    Some(args)
}