
pub fn execute(input: &str) {
    // extract the text after "echo" and the space after it
    let text = &input[5..].trim(); //trim any leading whitesapce

    // check for "" and remove them
    let unquoted_text = if text.starts_with('"') && text.ends_with('"') {
        &text[1..text.len() - 1] // remove both ""
    } else {
        text
    };

    // print the text
    println!("{}", unquoted_text);
}