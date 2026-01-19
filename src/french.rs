use std::collections::HashMap;

pub fn translate(string: &mut String, dict: &HashMap<&str, &str>) {
    for word in string.split(' ') {
        match dict.get(word) {
            Some(translation) => print!("{translation} "),
            None => print!("{word} "),
        }
    }
}
