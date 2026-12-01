use std::fs::File;
use std::io::Read;
use std::path::Path;

pub mod aoc_day_1;
pub mod aoc_day_2;
pub mod aoc_day_3;

pub fn read_file_contents(path: &Path) -> anyhow::Result<String> {
    let mut file = File::open(&path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;
    Ok(s)
}

pub fn parse_lines(contents: &str) -> Vec<&str> {
    contents.lines().filter(|line| !line.is_empty()).collect()
}
