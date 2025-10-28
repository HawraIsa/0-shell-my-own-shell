use std::env;   // use env to get current directory
use colored::*;

pub fn execute() {
    // get current working directory
    match env::current_dir() {
        Ok(path) => println!("{}", path.display().to_string().cyan()),  // print path
        Err(e) => eprintln!("{}: {}", "pwd".red(), e.to_string().yellow()),   // print err 
    }
}