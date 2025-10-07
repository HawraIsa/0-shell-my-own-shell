use std::io::{self, Write};  // input/output operations
use std::fs;                 // file system operations
use std::env;               // interaction with env

fn main() {
    // start an infinit loop to keep shell running
    loop {
        // display shell prompt symbol
        print!("$ ");
        // force any buffered output to ensure text is immediatly displayed
        io::stdout().flush().unwrap();

        // create a string to hold user input
        let mut input = String::new();
        // read a line of user input from stdin
        if io::stdin().read_line(&mut input).is_err() {
            break; // exit the loop on error
        }

        // remove trailing whitespace + newline char
        let input = input.trim();

        if input.is_empty() {
            continue; // skip empty input
        }

        if input == "exit" {
            break;  // exit the shell if user types `exit`
        }

        // run command based on user input
        execute_command(input);
    }
}
