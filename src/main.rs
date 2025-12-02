use std::fs;

use json_parser::JsonParser;

fn main() {
    let input = fs::read_to_string("test.json").expect("Can't read the data");

    let json = match JsonParser::from(input.as_str()) {
        Ok(value) => value,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    println!("{:?}", json)
}
