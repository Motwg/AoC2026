use std::fs;

pub fn read_file(input: &str) -> Vec<String> {
    fs::read_to_string(format!("data/{input}.txt"))
        .expect(&format!("File {input} not found"))
        .lines()
        .map(String::from)
        .collect()
}
