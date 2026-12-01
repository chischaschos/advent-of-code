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

    let start = 50i32;
    let limit = 100i32;

    // let mut lock = 65;
    //
    // let result = s.split("\n").map(|line| {
    //     let direction = line.chars().next().unwrap();
    //     let increment = line.parse::<u32>().unwrap();
    //     Rotation {direction, increment}
    // }).fold(lock , |acc, rot| {
    //     0
    //
    // });

    Ok(())
}

fn read_file_contents(path: &Path) -> anyhow::Result<String> {
    let mut file = File::open(&path)?;
    let mut s = String::new();
    file.read_to_string(&mut s)?;
    Ok(s)
}

fn split_rotation(input: &str) -> Rotation {
    let direction = input.chars().nth(0).unwrap();
    let increment = input[1..input.len()].parse::<u32>().unwrap();

    Rotation {
        direction,
        increment,
    }
}

fn rotate(input: Rotation, start: i32, limit: i32) -> i32 {
    if input.direction == 'R' {
        let r = start + input.increment as i32;
        ((r % limit) + limit) % limit
    } else if input.direction == 'L' {
        let r = start - input.increment as i32;
        ((r % limit) + limit) % limit
    } else {
        panic!("Unexpected direction: {}", input.direction);
    }
}

mod tests {
    use crate::aoc_day_1::{Rotation, rotate, split_rotation};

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
            50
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
            0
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
            0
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
            99
        );
    }


    #[test]
    fn test_split_rotate() -> anyhow::Result<()> {
        let mut start = 50i32;
        let limit = 100i32;

        let rotation = split_rotation("L68");
        start = rotate(rotation, start, limit);
        assert_eq!(start, 82);

        let rotation = split_rotation("L30");
        start = rotate(rotation, start, limit);
        assert_eq!(start, 52);

        let rotation = split_rotation("R48");
        start = rotate(rotation, start, limit);
        assert_eq!(start, 0);

        let rotation = split_rotation("L5");
        start = rotate(rotation, start, limit);
        assert_eq!(start, 95);

        let rotation = split_rotation("R60");
        start = rotate(rotation, start, limit);
        assert_eq!(start, 55);

        let rotation = split_rotation("L55");
        start = rotate(rotation, start, limit);
        assert_eq!(start, 0);

        let rotation = split_rotation("L1");
        start = rotate(rotation, start, limit);
        assert_eq!(start, 99);

        let rotation = split_rotation("L99");
        start = rotate(rotation, start, limit);
        assert_eq!(start, 0);

        let rotation = split_rotation("R14");
        start = rotate(rotation, start, limit);
        assert_eq!(start, 14);

        let rotation = split_rotation("L82");
        start = rotate(rotation, start, limit);
        assert_eq!(start, 32);

        Ok(())
    }
}
