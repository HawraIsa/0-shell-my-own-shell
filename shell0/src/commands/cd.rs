use std::env;
use std::path::Path;
use colored::Colorize;

pub fn execute(args: &[&str]) {
    // check if exactly one argument is provided
    if args.len() != 1 {
        println!("{}", "cd: expected one argument".red());
        return; // exit if the argument count is incorrect
    }
    // create a Path object from the argument
    let new_dir = Path::new(args[0]);

    //change the current directory
    match env::set_current_dir(&new_dir) {
        Ok(_) => {},    // success
        Err(e) => eprintln!("{}: {}", "cd".red(), e.to_string().yellow()),
    }
}