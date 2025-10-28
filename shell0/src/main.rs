use std::io::{self, Write};  // input/output operations
use colored::*; 

mod commands;       // import commands module

fn main() {
    // start an infinit loop to keep shell running
    loop {
        // display shell prompt symbol --> red color
        print!("{}","0_Shell$ ".bright_blue());
        // force any buffered output to ensure text is immediatly displayed
        io::stdout().flush().unwrap();

        // create a string to hold user input
        let mut input = String::new();

        // read a line of user input from stdin
        let bytes_read = io::stdin().read_line(&mut input);

        // handle EOF  of read err
        match bytes_read {
            Ok(0) => { // EOF detected
                println!("{}","\nExiting 0-shell...".red());
                break; // exit the loop on EOF
            }
            Ok(_) => {}
            Err(_) => { // handle any read errs
                println!("\nError reading input.");
                break;
            }
        }
        // read a line of user input from stdin
        // if io::stdin().read_line(&mut input).is_err() {
        //     // if an error occurs, check if its EOF
        //     println!("\nExisting shell..."); // print exit message
        //     break; // exit the loop on EOF
        // }

        // remove trailing whitespace + newline char
        let input = input.trim();

        if input.is_empty() {
            continue; // skip empty input
        }

        if input == "exit" {
            break;  // exit the shell if user types `exit`
        }

        // split input into command arguments
        let parts: Vec<&str> = input.split_whitespace().collect();
        let command = parts[0]; // the command is the first part
        let args = &parts[1..];  // the rest are arguments

        match command {
            "echo" => {
                if args.is_empty() {
                    println!("{}", "echo: missing arguments".yellow());
                }
            },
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
