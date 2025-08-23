/// Echo command - prints arguments to stdout
pub fn execute(args: Vec<String>) {
    if args.is_empty() {
        println!();
    } else {
        println!("{}", args.join(" "));
    }
}