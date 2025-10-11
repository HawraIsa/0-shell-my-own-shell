use std::fs;
use std::path::Path;

use colored::Colorize;

pub fn execute(args: &[&str]) {
    // check if at least one argument is provided
    if args.is_empty() {
        println!("rm: missing operand");
        return;
    }

    for arg in args {
        // create a Path object
        let path = Path::new(arg);

        // remove file or directory
        match fs::remove_dir_all(&path) {
            Ok(_) => println!("Removed directory: {}", arg.bright_purple()),
            Err(_e) => match fs::remove_file(&path) {
                Ok(_) => println!("Removed file: {}", arg.bright_purple()),
                Err(e) => println!("rm: {}: {}", arg.yellow(), e),
            },
        }
    }
}