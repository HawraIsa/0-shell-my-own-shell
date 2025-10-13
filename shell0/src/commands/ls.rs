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
            let max_length = files
            .iter()
            .map(|(f, _)| f.len())
            .max()
            .unwrap_or(0);

            // assume a fixed width of 80 chars, ensure >= 1 column
            let col_width = max_length + 2;
            let mut columns = if col_width == 0 { 1 } else { 80 / col_width };
            if columns == 0 { columns = 1; }

            let mut count = 0usize;

            for (file, is_dir )in files {
                // format file name based on whether its a directory
                let formatted_file: String = if is_dir {
                    file.green().to_string() // directories in green
                } else {
                    file.normal().to_string()
                };

                // pad using *raw* visible length to avoid counting ANSI codes
                let visible_len = file.chars().count();
                let pad = max_length.saturating_sub(visible_len);
                print!(" {}{} ", formatted_file, " ".repeat(pad));

                // align to the left
                count += 1;
               // print!(" {:<width$} ", formatted_file, width = max_length);
                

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
