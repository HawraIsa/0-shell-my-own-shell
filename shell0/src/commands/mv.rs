use std::fs;
use std::path::{Path, PathBuf};
use colored::*;

pub fn execute(args: &[&str]) {
    // check for the correct number of arguments
    if args.len() != 2 {
        eprintln!("{}","Usage: mv <source> <destination>".yellow());
        return;
    }

    // create Path objects for the source & detination
    let source = Path::new(args[0]);
    let destination = Path::new(args[1]);

    // move the file/directory
    let result = if destination.is_dir() {
        // if the destination is a directory, create a new path for the moved file
        let mut new_path = PathBuf::from(destination); // start with destination dir

        // append the original file name
        new_path.push(source.file_name().unwrap());

        // move the file to the new path
        fs::rename(&source, &new_path)
    } else {
        // if destination is not a directort, just rename it
        fs::rename(&source, &destination)
    };

    // handle the result of the move operation
    match result {
        Ok(_) => {
            println!("{}: '{}' to '{}'", "Moved".bright_purple(), source.display(), destination.display());
        }
        Err(e) => {
            eprintln!("{}: '{}': {}", "Error moving".red(), source.display(), e);
        }
    }
}