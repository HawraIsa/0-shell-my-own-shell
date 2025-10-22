use chrono::{DateTime, Local}; // date & time handling
use colored::Colorize; // color handling
use std::fs; // file system operations
use std::os::unix::fs::{MetadataExt, PermissionsExt}; // for unix-specific metadata like file size & for uid/gid
use users::{get_group_by_gid, get_user_by_uid}; // map uid/gid -> names

pub fn execute(args: &[&str]) {
    // check for flags
    let show_all = args.iter().any(|&arg| arg == "-a"); 
    let show_details = args.iter().any(|&arg| arg == "-l"); 
    let show_type = args.iter().any(|&arg| arg == "-F");

    // read the current directory
    match fs::read_dir(".") {
        Ok(entries) => { // if succesful
            // create a vec to store file info
            let mut files: Vec<(String, bool, Option<fs::Metadata>)> = Vec::new();
            // iterate over each entry
            for entry in entries {
                match entry {
                    Ok(entry) => {
                        // get file name
                        let file_name = entry.file_name().to_string_lossy().into_owned();
                        // check if its a directory
                        let is_dir = entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false);
                        // get file metadata
                        let metadata = entry.metadata().ok();

                        // if ls -a OR if file name doesnt start with a dot
                        if show_all || !file_name.starts_with('.') {
                            // add file info to the list
                            files.push((file_name, is_dir, metadata));
                        }
                    } // print err if occurs
                    Err(e) => {
                        eprintln!("ls: {}", e);
                    }
                }
            }

            // add current (.) and parent (..) directories if -a is set
            if show_all {
                files.push((".".to_string(), true, fs::metadata(".").ok()));
                files.push(("..".to_string(), true, fs::metadata("..").ok()));
            }

            // sort files a to z
            files.sort_by(|a, b| a.0.cmp(&b.0));

            // handle output based on flags
            if show_details {
                // print "total" 1st: sum of st_blocks
                let total_blocks_1k: i64 = files
                    .iter()     // get block sizes
                    .filter_map(|(_, _, m)| m.as_ref().map(|mm| mm.blocks() as i64))
                    .map(|blocks_512| blocks_512 / 2) // convert 512-byte blocks --> 1K blocks
                    .sum(); // print total
                println!("total {total_blocks_1k}");

                // print details for ls -l
                for (file, is_dir, metadata_opt) in &files {
                    // get metadata without moving it
                    let (mode, nlink, uid, gid, size, time_str) =
                        if let Some(m) = metadata_opt.as_ref() { // if metadata exist
                            let mode = m.permissions().mode(); // get permissions
                            let nlink = m.nlink();  // get no. of links
                            let uid = m.uid(); // get user ID
                            let gid = m.gid(); // get group ID
                            let size = m.size(); // get file size
                            // get modified time, convert to DateTime then format it
                            let time_str = if let Ok(st) = m.modified() {
                                let dt: DateTime<Local> = DateTime::from(st);
                                // match GNU ls style: "Oct 15 13:39"
                                dt.format("%b %e %H:%M").to_string()
                            } else {
                                "??? ?? ??:??".into() // default if err
                            };
                            // return details
                            (mode, nlink, uid, gid, size, time_str)
                        } else { // default if no metadata
                            (0, 0, 0, 0, 0, "??? ?? ??:??".into())
                        };

                    // owner/group names (fallback to numeric)
                    let user = get_user_by_uid(uid)
                        .map(|u| u.name().to_string_lossy().into_owned())
                        .unwrap_or_else(|| uid.to_string()); // get username
                    let group = get_group_by_gid(gid)
                        .map(|g| g.name().to_string_lossy().into_owned())
                        .unwrap_or_else(|| gid.to_string()); // get group name

                    // get permission string
                    let perm_str = perm_string(mode, *is_dir);
                    let name_colored = if *is_dir {
                        file.green().to_string() // dir = green
                    } else {
                        file.normal().to_string() // file = normal
                    };
                    // type indicator for directories
                    let type_indicator = if show_type && *is_dir { "/" } else { "" };
                    // print file details
                    println!(
                        "{perm} {links:>2} {owner} {group} {size:>6} {time} {name}{ti}",
                        perm = perm_str,
                        links = nlink,
                        owner = user,
                        group = group,
                        size = size,
                        time = time_str,
                        name = name_colored,
                        ti = type_indicator
                    );
                }
            } else {
                // print files in a formatted grid just like the real ls
                let max_length = files.iter().map(|(f, _, _)| f.len()).max().unwrap_or(0);

                // assume a fixed width of 80 chars, ensure >= 1 column
                let col_width = max_length + 2;
                let mut columns = if col_width == 0 { 1 } else { 60 / col_width };
                if columns == 0 {
                    columns = 1;
                }
                // file counter
                let mut count = 0usize;

                for (file, is_dir, _) in files {
                    // format file name based on whether its a directory
                    let formatted_file: String = if is_dir {
                        file.green().to_string() // directories in green
                    } else {
                        file.normal().to_string()
                    };

                    // append a type indicator if -F is set
                    let type_indicator = if show_type {
                        if is_dir {
                            "/" // append slash for dir's
                        // } else if file.ends_with(".sh") || file.ends_with(".exe") {
                        //     "*"     // append asterisk for executable files
                        // }
                        } else {
                            "" // no indicator for regular files
                        }
                    } else {
                        "" // no indicator for regular files
                    };

                    // pad file name for alighnment, count visible chars
                    let visible_len = file.chars().count();
                    // determine padding & print file name with padding
                    let pad = max_length.saturating_sub(visible_len);
                    print!(" {}{}{} ", formatted_file, type_indicator, " ".repeat(pad));

                    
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
        }
        // print error if occurs
        Err(e) => {
            eprintln!("ls: {}", e);
        }
    }
}

// create permission string function
fn perm_string(mode: u32, is_dir: bool) -> String {
    // create a string with capacity
    let mut s = String::with_capacity(10);

    // example. `0o400` : the octal value for read permission --> 0 means no permission
    // example. `mode`  : owner/group/others
    s.push(if is_dir { 'd' } else { '-' }); // file type
    s.push(if mode & 0o400 != 0 { 'r' } else { '-' }); // read permission (owner)
    s.push(if mode & 0o200 != 0 { 'w' } else { '-' }); // write permission (owner)
    s.push(if mode & 0o100 != 0 { 'x' } else { '-' }); // execute permission (owner)
    s.push(if mode & 0o040 != 0 { 'r' } else { '-' }); // read permission (group)
    s.push(if mode & 0o020 != 0 { 'w' } else { '-' }); // write permission (group)
    s.push(if mode & 0o010 != 0 { 'x' } else { '-' }); // execute permission (group)
    s.push(if mode & 0o004 != 0 { 'r' } else { '-' }); // read permission (others)
    s.push(if mode & 0o002 != 0 { 'w' } else { '-' }); // write permission (others)
    s.push(if mode & 0o001 != 0 { 'x' } else { '-' }); // execute permission (others)
    s // return the string
}
