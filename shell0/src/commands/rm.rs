use std::fs;
use std::path::Path;

use colored::Colorize;

pub fn execute(args: &[&str]) {
    // check if at least one argument is provided
    if args.is_empty() {
        println!("rm: missing operand");
        return;
    }

    // flag for recursive removal
    let mut recursive = false;
    // vec to hold target paths
    let mut targets = Vec::new();

    // parse arguments for flags and targets
    for arg in args {
        if *arg == "-r" || *arg == "--recursive" {
            recursive = true;
        } else {
            targets.push(arg); // add target to the list
        }
    }

    // if not targets were specified, print an err
    if targets.is_empty() {
        println!("rm: missing operand");
        return;
    }

    // remove each target
    for arg in &targets {
        let path = Path::new(arg); // create a Path object

        // handle rm -r
        if recursive {
            match fs::remove_dir_all(&path) {
                Ok(_) => println!("Removed directory and its contents: {}", arg.bright_purple()),
                Err(e) => println!("rm: {}: {}", arg.yellow(), e),
            }
        } else {
            // handle normal rm -> remove file or directory
            if path.is_dir() {
                println!("rm: Cannot remove {}: Is a directory", arg.yellow());
            } else {
                match fs::remove_file(&path) {
                    Ok(_) => println!("Removed file: {}", arg.bright_purple()),
                    Err(e) => println!("rm: {}: {}", arg.yellow(), e),
                }
            }
        }
    }
}
