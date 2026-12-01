use crate::read_file_contents;
use itertools::Itertools;
use std::path::Path;

pub fn run() -> anyhow::Result<()> {
    let path = Path::new("inputs/d2.txt");
    let contents = read_file_contents(path)?;
    let total: u64 = contents
        .split(',')
        .map(find_twins)
        .flatten().sum();
    println!("The answer to part 2 is: {total}");

    Ok(())
}

pub fn find_twins(line: &str) -> Vec<u64> {
    let range_str = line.trim();
    let mut parts = range_str.split('-');
    
    let range_start = match parts.next().and_then(|s| s.parse::<u64>().ok()) {
        Some(num) => num,
        None => return Vec::new(), // Return empty vec on parse error
    };
    
    let range_end = match parts.next().and_then(|s| s.parse::<u64>().ok()) {
        Some(num) => num,
        None => return Vec::new(), // Return empty vec on parse error
    };

    let mut twins = Vec::new();

    for i in range_start..=range_end {
        let i_str = i.to_string();

        if is_valid_input(&i_str) {
            twins.push(i);
        }
    }

    twins
}

pub fn is_valid_input(input: &str) -> bool {
    let len = input.len();
    if len < 2 {
        return false;
    }

    // A "twin" must be composed of at least two identical parts.
    // So, we check for chunk sizes from 1 up to half the length of the string.
    for chunk_size in 1..=(len / 2) {
        // If the string's length is not divisible by the chunk size,
        // it can't be formed by repeating chunks of this size.
        if len % chunk_size != 0 {
            continue;
        }

        // Get the first chunk as a slice. No allocation needed.
        let first_chunk = &input[0..chunk_size];
        
        // Use the `all` iterator adapter for a clean and efficient check.
        // It will short-circuit and return `false` on the first mismatch.
        let all_match = input
            .as_bytes()
            .chunks(chunk_size)
            .all(|chunk| chunk == first_chunk.as_bytes());

        if all_match {
            return true; // Found a valid repeating pattern.
        }
    }

    false
}

#[cfg(test)]
mod tests {

    use crate::aoc_day_2::is_valid_input;

    #[test]
    fn test_find_range() {
        let range_str = "1188511880-1188511890";
        let split = range_str.split('-').collect::<Vec<&str>>();
        let range_start = split[0].parse::<u64>().unwrap();
        let range_end = split[1].parse::<u64>().unwrap();

        let mut twins = Vec::new();

        for i in range_start..=range_end {
            let i_str = i.to_string();

            if is_valid_input(&i_str) {
                twins.push(i_str);
            }
        }

        assert_eq!(twins.len(), 1);
    }

    #[test]
    fn test_find_groups() {
        let input = "11";
        assert!(is_valid_input(input));

        let input = "12";
        assert!(!is_valid_input(input));

        let input = "1212";
        assert!(is_valid_input(input));

        let input = "12121";
        assert!(!is_valid_input(input));
    }
}
