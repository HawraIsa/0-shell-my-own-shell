use colored::*; // coloring text
use std::fs::{File, OpenOptions};   // file handling
use std::io::{self, Read, Write};   // read & write
use std::path::Path; // path handling

pub fn execute(args: &[&str]) {
    // check if the correct num of args is provided (cp needs two arguments)
    if args.len() != 2 {
        eprintln!("{}", "Usage: cp <source> <destination>".yellow());
        return;
    }

    // create path object for each soruce file & destination file
    let src = Path::new(args[0]); 
    let dst = Path::new(args[1]); 

    // determine final destination path
    let final_dst = if dst.is_dir() { // if its a directory, combine with source name
        dst.join(src.file_name().unwrap_or_default())
    } else {
        // use the provided destination
        dst.to_path_buf()
    };

    // try to copy the file
    if let Err(e) = copy_file(src, &final_dst) {
        eprintln!( // print err msg if fails
            "{}: failed to copy from '{}' to '{}': {}",
            "cp".red(),
            src.display().to_string().red(),
            final_dst.display().to_string().red(),
            e.to_string().yellow()
        );
    } else { // print success msg
        println!(
            "{} '{}' {} '{}'",
            "Copied".green().bold(),
            src.display().to_string().cyan(),
            "→".bright_white(),
            final_dst.display().to_string().cyan()
        );
    }
}

// perform the actual copy
fn copy_file(src: &Path, dst: &Path) -> io::Result<()> {
    // open source file
    let mut source_file = File::open(src)?;

    let mut dest_file = OpenOptions::new()
        .create(true) // create if not exist
        .write(true) // open for writing
        .truncate(true) // clear if exist
        .open(dst)?; // open destination file

    // 1-byte buffer
    let mut byte = [0u8; 1];

    loop {
        // read one byte at a time
        let bytes_read = source_file.read(&mut byte)?;

        if bytes_read == 0 {
            // no more bytes ? then finished copying
            break;
        }

        // write that one byte into the destination
        let result = dest_file.write(&byte);
        if let Err(e) = result {
            // Handle write errors manually
            eprintln!("Write error: {}", e);
            return Err(e);
        }
    }
    // ensure data is written
    dest_file.flush()?; 
    Ok(()) // return success
}
