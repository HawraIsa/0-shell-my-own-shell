### Checklist

#### Core Requirements
- [ ] Display a prompt (`$ `) and wait for user input
- [ ] Parse and execute user commands
- [ ] Return to the prompt ONLY after command execution completes
- [ ] Handle Ctrl + D (EOF) to exit the shell
- [ ] Implement the following commands:
  - [ ] `echo`
  - [ ] `cd`
  - [ ] `ls`
    - [ ] `ls -l`
    - [ ] `ls -a`
    - [ ] `ls -F`
  - [ ] `pwd`
  - [ ] `cat`
  - [ ] `cp`
  - [ ] `rm`
    - [ ] `rm -r`
  - [ ] `mv`
  - [ ] `mkdir`
  - [ ] `exit`
- [ ] Display an error message for unrecognized commands without crashing

#### Bonus Features
- [ ] Handle Ctrl + C
- [ ] Implement command history
- [ ] Implement auto-completion
- [ ] Support for colorized output
- [ ] Implement command chaining with `;`
- [ ] Implement I/O redirection
- [ ] Support for environment variables
- [ ] Implement a -help- command
