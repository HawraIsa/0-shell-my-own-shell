use colored::*;
use std::{
    env,
    io::{self, Write},
}; // input/output operations

mod commands; // import commands module

fn main() {
    // start an infinit loop to keep shell running
    loop {
        // get the current working directory
        let current_dir = env::current_dir().unwrap();

        // display shell prompt
        print!("{} ", current_dir.display().to_string().bright_magenta());
        print!("$ "); // display the symbol
        // force any buffered output to ensure text is immediatly displayed
        io::stdout().flush().unwrap();

        // create a string to hold user input
        let mut input = String::new();

        // read a line of user input from stdin
        let bytes_read = io::stdin().read_line(&mut input);

        // handle EOF  of read err
        match bytes_read {
            Ok(0) => {
                // EOF detected
                println!("{}", "\nExiting 0-shell on EOF...".on_red());
                break; // exit the loop on EOF
            }
            Ok(_) => {}
            Err(_) => {
                // handle any read errs
                println!("\nError reading input.");
                break;
            }
        }

        // remove trailing whitespace + newline char
        let input = input.trim();

        if input.is_empty() {
            continue; // skip empty input
        }

        if input == "exit" {
            break; // exit the shell if user types `exit`
        }

        // split input into command arguments
        let parts: Vec<&str> = input.split_whitespace().collect();
        let command = parts[0]; // the command is the first part
        let args = &parts[1..]; // the rest are arguments

        match command {
            "help" => {
                // display help
                display_help();
            }
            "echo" => {
                if args.is_empty() {
                    println!("{}", "echo: missing arguments".yellow());
                }
            }
            "pwd" => commands::pwd::execute(),
            "ls" => commands::ls::execute(args),
            "cd" => commands::cd::execute(args),
            "rm" => commands::rm::execute(args),
            "mkdir" => commands::mkdir::execute(args),
            "cat" => commands::cat::execute(args),
            "mv" => commands::mv::execute(args),
            "cp" => commands::cp::execute(args),
            _ => println!("{}: command not found", command.yellow()),
        }

        // run command based on user input
        commands::execute_command(input);
    }
}

// display help info
fn display_help() {
    println!("{}", "Available commands:".bright_blue());
    println!("  {} - {}", "help".green(), "Display this help message");
    println!(
        "  {} - {}",
        "echo".green(),
        "Print arguments to the terminal"
    );
    println!(
        "  {} - {}",
        "pwd".green(),
        "Print the current working directory"
    );
    println!(
        "  {} - {}",
        "ls [options]".green(),
        "List files in the current directory"
    );
    println!("      {} - {}", "-a".yellow(), "Include hidden files");
    println!("      {} - {}", "-l".yellow(), "Use a long listing format");
    println!(
        "      {} - {}",
        "-F".yellow(),
        "Append indicator (one of */) to entries"
    );
    println!(
        "  {} - {}",
        "cd <dir>".green(),
        "Change the current directory"
    );
    println!(
        "  {} - {}",
        "rm [options] <file>".green(),
        "Remove a file or directory"
    );
    println!(
        "      {} - {}",
        "-r".yellow(),
        "Remove directories and their contents recursively"
    );
    println!("  {} - {}", "mkdir <dir>".green(), "Create a new directory");
    println!(
        "  {} - {}",
        "cat <file>".green(),
        "Display the contents of a file"
    );
}
