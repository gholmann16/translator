use std::io;
use std::fs;
use std::collections::HashMap;

mod french;

fn main() {
    let stdin = io::stdin();
    let input = &mut String::new(); // not a mutable string, a mutable string reference ready to be passed
    input.clear();
    let _ = stdin.read_line(input);

    let mut dict: HashMap<&str, &str> = HashMap::new();
    let contents = fs::read_to_string("french.dict").unwrap();
    for line in contents.lines() {
        let arr: Vec<&str> = line.split(' ').collect();
        dict.insert(arr[0], arr[1]);
    }

    french::translate(input, &dict);
}
