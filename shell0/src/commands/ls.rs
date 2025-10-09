use std::fs; // file system operations

pub fn execute() {
    // read the current directory
    match fs::read_dir(".") {
        Ok(entries) => {
            let mut files: Vec<String> = Vec::new();

            for entry in entries {
                match entry {
                    Ok(entry) => {
                        // collect file/directory names
                        files.push(entry.file_name().to_string_lossy().into_owned());

                        // print file/directory name
                        //println!("{}", entry.file_name().to_string_lossy());
                    } // print err if occurs
                    Err(e) => {
                        eprintln!("ls: {}", e);
                    }
                }
            }
            // print files in a formatted grid just like the real ls
            let max_length = files.iter().map(|f| f.len()).max().unwrap_or(0);
            // assume a fixed width of 80 chars
            let columns = 80 / (max_length + 1);
            let mut count = 0;

            for file in files {
                // align to the left
                print!("{:<width$}", file, width = max_length);
                count += 1;

                // print a new line if we reach the column limit
                if count % columns == 0 {
                    println!();
                }
            }

            // final newline if there are remaining files
            if count % columns != 0 {
                println!();
            }
        }
        // print error if occurs
        Err(e) => {
            eprintln!("ls: {}", e);
        }
    }
}
