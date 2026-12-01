use crate::read_file_contents;
use std::path::Path;

pub fn run() -> anyhow::Result<()> {
    let path = Path::new("inputs/d2.txt");
    let contents = read_file_contents(path)?;
    let result = contents
        .split(',')
        .map(find_twins)
        .flatten()
        .collect::<Vec<u64>>();

    let total: u64 = result.iter().sum();
    println!("The answer to part 2 is: {total}");

    Ok(())
}

pub fn find_twins(line: &str) -> Vec<u64> {
    let range_str = line.trim();
    let split = range_str.split('-').collect::<Vec<&str>>();
    dbg!(&split);
    let range_start = split[0].parse::<u64>().unwrap();
    let range_end = split[1].parse::<u64>().unwrap();

    let mut twins = Vec::new();

    for i in range_start..=range_end {
        let i_str = i.to_string();

        if i_str.len() % 2 != 0 {
            continue;
        }
        let mid_point = i_str.len() / 2;

        let l_half = &i_str[0..mid_point];
        let r_half = &i_str[mid_point..];

        if l_half == r_half {
            // println!("{} {}", l_half, r_half);
            twins.push(i);
        }
    }

    twins
}

mod tests {

    #[test]
    fn test_find_range() {
        let range_str = "1188511880-1188511890";

        let mut twins_count = 0;

        for i in range_start..=range_end {
            let i_str = i.to_string();

            if i_str.len() % 2 != 0 {
                continue;
            }
            let mid_point = i_str.len() / 2;

            let l_half = &i_str[0..mid_point];
            let r_half = &i_str[mid_point..];

            if l_half == r_half {
                println!("{} {}", l_half, r_half);
                twins_count += 1;
            }
        }

        assert_eq!(twins_count, 10);
    }

    // #[test]
    // fn test_find_ranges() {
    //     let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
    //     let result = contents.split(',').map(find_range).collect::<Vec<u64>>();

    // }
}
