use std::fs; // file system operations
//use std::path::Path;
use colored::Colorize;  // path handling

pub fn execute() {
    // read the current directory
    match fs::read_dir(".") {
        Ok(entries) => {
            // tuple for name & is_dir
            let mut files: Vec<(String,bool)> = Vec::new();

            for entry in entries {
                match entry {
                    Ok(entry) => {
                        let file_name = entry.file_name().to_string_lossy().into_owned();
                        let is_dir = entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false);
                        // collect file/directory names
                        files.push((file_name, is_dir));

                        // print file/directory name
                        //println!("{}", entry.file_name().to_string_lossy());
                    } // print err if occurs
                    Err(e) => {
                        eprintln!("ls: {}", e);
                    }
                }
            }

            // sort files a to z
            files.sort_by(|a, b| a.0.cmp(&b.0));

            // print files in a formatted grid just like the real ls
            let max_length = files.iter().map(|(f, _)| f.len()).max().unwrap_or(0);
            // assume a fixed width of 80 chars
            let columns = 80 / (max_length + 2);
            let mut count = 0;

            for (file, is_dir )in files {
                // format file name based on whether its a directory
                let formatted_file = if is_dir {
                    file.green() // directories in green
                } else {
                    file.normal()
                };

                // align to the left
                print!(" {:<width$} ", formatted_file, width = max_length);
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
