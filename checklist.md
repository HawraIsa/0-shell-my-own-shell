### Checklist

#### Core Requirements
- [x] Display a prompt (`$ `) and wait for user input
- [x] Parse and execute user commands
- [x] Return to the prompt ONLY after command execution completes
- [x] Handle Ctrl + D (EOF) to exit the shell
- [x] Implement the following commands:
  - [x] `echo`
  - [x] `cd`
  - [x] `ls`
    - [x] `ls -l`
    - [x] `ls -a`
    - [x] `ls -F`
  - [x] `pwd`
  - [x] `cat`
  - [x] `cp`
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
- [x] Support for colorized output
- [ ] Implement command chaining with `;`
- [ ] Implement I/O redirection
- [ ] Support for environment variables
- [x] Implement a -help- command
