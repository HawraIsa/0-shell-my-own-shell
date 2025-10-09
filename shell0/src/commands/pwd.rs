use std::env;   // use env to get current directory

pub fn execute() {
    // get current working directory
    match env::current_dir() {
        Ok(path) => println!("{}", path.display()),  // print path
        Err(e) => println!("pwd: {}", e),   // print err 
    }
}