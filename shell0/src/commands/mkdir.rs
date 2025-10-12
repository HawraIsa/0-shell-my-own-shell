use std::fs;
use std::path::Path;
use colored::Colorize;

pub fn execute(args: &[&str]) {
    // check if at least 1 argument is provided
    if args.is_empty() {
        println!("mkdir: missing operand");
        return;
    }

    // create each specified directory
    for arg in args {
        let path = Path::new(arg); // create a path object

        // create the directory
        match fs::create_dir_all(&path) {
            Ok(_) => println!("Created directory: {}", arg.bright_purple()),
            Err(e) => println!("mkdir: {}: {}", arg.yellow(), e),
        }
    }
}
