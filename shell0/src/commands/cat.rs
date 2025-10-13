use std::fs;
use std::io::{self, BufRead};
use std::path::Path;
use colored::*;

pub fn execute(args: &[&str]) {
    // check if at least oen argument is given
    if args.is_empty() {
        eprintln!("{}","Usage: cat <file1>".yellow());
        return;
    }

    // iterate over the provided file paths
    for &arg in args {
        let path = Path::new(arg);

        // read the file
        match fs::File::open(&path) {
            Ok(file) => {
                let reader = io::BufReader::new(file);

                for line in reader.lines() {
                    match line {
                        Ok(content) => println!("{}", content),
                        Err(e) => eprintln!("{}: {}", "Error reading line".red(), e),
                    }
                }
            }
            Err(e) => {
                eprintln!("{}: '{}': {}", "Error opening file".red(), arg, e);
            }
        }
    }
}
