use std::fs::File;
use std::io::Read;
use std::path::Path;

pub struct Rotation {
    direction: char,
    increment: u32,
}

pub fn run() -> anyhow::Result<()> {
    let path = Path::new("inputs/d1.txt");
    let contents = read_file_contents(path)?;
    let result = find_password(
        &contents
            .split('\n')
            .filter(|line| !line.is_empty())
            .into_iter()
            .collect::<Vec<&str>>(),
    );

    println!("The answer to part 1 is: {}", result);

    Ok(())
}

pub fn find_password(lines: &[&str]) -> u32 {
    let mut current_position = 50i32;
    let limit = 100i32;
    let mut total_zero_crossings = 0;

    for line in lines {
        let rotation = split_rotation(line);
        let (new_pos, zero_crossings) = rotate(rotation, current_position, limit);
        current_position = new_pos;
        total_zero_crossings += zero_crossings;
    }

    total_zero_crossings as u32
}

pub fn read_file_contents(path: &Path) -> anyhow::Result<String> {
    let mut file = File::open(&path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;
    Ok(s)
}

pub fn split_rotation(input: &str) -> Rotation {
    let direction = input.chars().nth(0).unwrap();
    let increment = input[1..input.len()].parse::<u32>().unwrap();

    Rotation {
        direction,
        increment,
    }
}

fn rotate(input: Rotation, start: i32, limit: i32) -> (i32, i32) {
    let initial_unwrapped = start;
    let final_unwrapped = if input.direction == 'R' {
        initial_unwrapped + input.increment as i32
    } else if input.direction == 'L' {
        initial_unwrapped - input.increment as i32
    } else {
        panic!("Unexpected direction: {}", input.direction);
    };

    let mut zero_crossings = 0;

    if initial_unwrapped < final_unwrapped {
        // Moving R
        for pos in (initial_unwrapped + 1)..=final_unwrapped {
            if pos % limit == 0 {
                zero_crossings += 1;
            }
        }
    } else if initial_unwrapped > final_unwrapped {
        // Moving L
        for pos in (final_unwrapped..(initial_unwrapped)).rev() {
            if pos % limit == 0 {
                zero_crossings += 1;
            }
        }
    }
    // If initial_unwrapped == final_unwrapped, no movement, so 0 crossings.

    let new_position = ((final_unwrapped % limit) + limit) % limit;

    (new_position, zero_crossings)
}

mod tests {
    use crate::aoc_day_1::{Rotation, find_password, rotate, split_rotation};

    #[test]
    fn test_split_rotation() -> anyhow::Result<()> {
        let rotation = split_rotation("R1");
        assert_eq!(rotation.direction, 'R');
        assert_eq!(rotation.increment, 1);

        let rotation = split_rotation("L100");
        assert_eq!(rotation.direction, 'L');
        assert_eq!(rotation.increment, 100);
        Ok(())
    }

    #[test]
    #[ignore]
    fn test_rotate() {
        assert_eq!(
            rotate(
                Rotation {
                    direction: 'R',
                    increment: 0
                },
                50i32,
                100i32,
            ),
            (50, 0)
        );
        assert_eq!(
            rotate(
                Rotation {
                    direction: 'R',
                    increment: 50
                },
                50i32,
                100i32,
            ),
            (0, 1)
        );
        assert_eq!(
            rotate(
                Rotation {
                    direction: 'L',
                    increment: 50
                },
                50i32,
                100i32,
            ),
            (0, 1)
        );
        assert_eq!(
            rotate(
                Rotation {
                    direction: 'L',
                    increment: 51
                },
                50i32,
                100i32,
            ),
            (99, 1)
        );
    }

    #[test]
    fn test_sequential_rotations() -> anyhow::Result<()> {
        let mut start = 50i32;
        let limit = 100i32;

        let rotation = split_rotation("L68");
        start = rotate(rotation, start, limit).0;
        assert_eq!(start, 82);

        let rotation = split_rotation("L30");
        start = rotate(rotation, start, limit).0;
        assert_eq!(start, 52);

        let rotation = split_rotation("R48");
        start = rotate(rotation, start, limit).0;
        assert_eq!(start, 0);

        let rotation = split_rotation("L5");
        start = rotate(rotation, start, limit).0;
        assert_eq!(start, 95);

        let rotation = split_rotation("R60");
        start = rotate(rotation, start, limit).0;
        assert_eq!(start, 55);

        let rotation = split_rotation("L55");
        start = rotate(rotation, start, limit).0;
        assert_eq!(start, 0);

        let rotation = split_rotation("L1");
        start = rotate(rotation, start, limit).0;
        assert_eq!(start, 99);

        let rotation = split_rotation("L99");
        start = rotate(rotation, start, limit).0;
        assert_eq!(start, 0);

        let rotation = split_rotation("R14");
        start = rotate(rotation, start, limit).0;
        assert_eq!(start, 14);

        let rotation = split_rotation("L82");
        start = rotate(rotation, start, limit).0;
        assert_eq!(start, 32);

        Ok(())
    }

    #[test]
    fn test_find_password() -> anyhow::Result<()> {
        let rotations_str = vec![
            "L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14", "L82",
        ];
        assert_eq!(find_password(&rotations_str), 6);
        Ok(())
    }
}
