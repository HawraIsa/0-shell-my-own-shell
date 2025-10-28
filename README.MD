# 0-Shell

## Overview
`0-shell` is a small unix-like shell implemented from scratch in Rust, designed to run some core unix commands.

## Table of Contents
- [Overview](#overview)
- [Features](#features)
- [Installation](#installation)
- [File Structure](#file-structure)
- [Testing Some Commands](#testing-some-commands)
- [Bonus](#bonus)

## Features
- Display a prompt (`$ `) and wait for user input.
- parse & excute basic unix commands :
    - `echo`
    - `cd`
    - `ls` with (`-l` + `-a` + `-F`)
    - `pwd`
    - `cat`
    - `cp`
    - `rm` with (`-r`)
    - `mv`
    - `mkdir`
    - `exit`
- handle EOF `Ctrl + D` to exit the shell
- provide error messages for unrecognized commands.

> **NOTE** : No external binaries or system calls that spawn them

> **NOTE** : If a command is unrecognized, print:
Command '<name>' not found

> **NOTE** : Only basic command syntax is required
(No piping |, no redirection >, no globbing *, etc.)

> **NOTE** : Shell behavior should align with Unix conventions

> **NOTE** : NO crashing

## Installation 
1. Ensure you have `Rust` & `Cargo` installed.
    - You can install Rust by following the instructions at [rustup.rs](https://rustup.rs/).

2. Clone this repo:
```bash
    git clone <repository-url>
    cd 0-shell
    cd shell0

    # run my shell
    cargo run --bin shell0

```

## File Structure

shell0/
├── Cargo.toml
└── src/
    ├── main.rs         # shell start + `exit` command
    ├── commands/
    │   ├── mod.rs      # connect all command files + execute command function
    │   ├── echo.rs     # `echo` (print text)
    │   ├── pwd.rs      # `pwd`  (show current directory)
    │   ├── cd.rs       # `cd`   (change directory)
    │   ├── ls.rs       # `ls`   (list files)
    │   ├── mkdir.rs    # `mkdir`(create a directory)
    │   ├── rm.rs       # `rm`   (remove file)
    │   ├── mv.rs       # `mv`   (move/rename file)
    │   └── cp.rs       # `cp`   (copy file)

## Testing Some Commands

```bash
# cd shell0 then run shell
cargo run --bin shell0

# test `echo` command
echo "something!"     
echo hello
echo something else

# test `pwd` command
pwd

# test `ls` command
ls

# test `ls -a` command
touch .hiddenfile # ---- outside my shell
ls -a             # ---- inside my shell

# test `cat` command
# ---- create a text file called test.txt with (Hello) inside
cat test.txt

# to see all commands and how to use them
help

```

## Bonus
you may check `checklist.md` file to see whats achieved including bonus tasks.
