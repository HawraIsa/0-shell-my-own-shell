pub mod echo;
pub mod pwd;
pub mod cd;
pub mod ls;
pub mod mkdir;
pub mod rm;
pub mod mv;
pub mod cp;
pub mod cat;

// excute commands based on user input
pub fn execute_command(input: &str) {
   if input.starts_with("echo ") {
    echo::execute(input);   // call echo command
   }
}