### Checklist

#### Core Requirements
- [x] Display a prompt (`$ `) and wait for user input
- [x] Parse and execute user commands
- [ ] Return to the prompt ONLY after command execution completes
- [ ] Handle Ctrl + D (EOF) to exit the shell
- [ ] Implement the following commands:
  - [x] `echo`
  - [x] `cd`
  - [ ] `ls`
    - [ ] `ls -l`
    - [ ] `ls -a`
    - [ ] `ls -F`
  - [x] `pwd`
  - [x] `cat`
  - [ ] `cp`
  - [x] `rm`
    - [x] `rm -r`
  - [x] `mv`
  - [x] `mkdir`
  - [x] `exit`
- [x] Display an error message for unrecognized commands without crashing

#### Bonus Features
- [ ] Handle Ctrl + C
- [ ] Implement command history
- [ ] Implement auto-completion
- [ ] Support for colorized output
- [ ] Implement command chaining with `;`
- [ ] Implement I/O redirection
- [ ] Support for environment variables
- [ ] Implement a -help- command
