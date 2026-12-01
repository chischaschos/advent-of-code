use std::path::Path;

use crate::parse_lines;

pub fn run() -> anyhow::Result<()> {
    let path = Path::new("inputs/d3.txt");
    let contents = crate::read_file_contents(path)?;
    let result = find_max_joltages(parse_lines(&contents))?;

    println!("The answer to part 1 is: {}", result.iter().map(|&x| x as u16).sum::<u16>());

    Ok(())
}

pub fn find_max_joltages(lines: Vec<&str>) -> anyhow::Result<Vec<u8>> {
    let mut result: Vec<u8> = Vec::new();

    for line in lines {
        let n: Vec<u8> = line
            .chars()
            .map(|c| {
                c.to_digit(10)
                    .map(|d| d as u8) // Convert u32 to u8
                    .ok_or_else(|| anyhow::anyhow!("Invalid char: {}", c))
            })
            .collect::<Result<Vec<u8>, _>>()?; // Collect into a Result<Vec<u8>, Error> then unwrap with ?

        let (idx, value) = n.iter().enumerate().max_by_key(|&(_, &val)| val).unwrap();

        let value_2nd = if idx == n.len() - 1 {
            let rev_rest_n = n.iter().rev().collect::<Vec<&u8>>();

            let (idx_2nd, value_2nd) = rev_rest_n[1..]
                .iter()
                .enumerate()
                .max_by_key(|&(_, &val)| val)
                .unwrap();

            &value_2nd.clone()
        } else {
            let rest_n = &n[idx + 1..];
            let (idx_2nd, value_2nd) = rest_n
                .iter()
                .enumerate()
                .max_by_key(|&(_, &val)| val)
                .unwrap();
            &value_2nd.clone()
        };

        result.push(value * 10 + value_2nd);
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_find_two_largest() -> anyhow::Result<()> {
        let n_str = "987654321111111";

        // let mut max_joltage = Vec::new();

        let n: Vec<u8> = n_str
            .chars()
            .map(|c| {
                c.to_digit(10)
                    .map(|d| d as u8) // Convert u32 to u8
                    .ok_or_else(|| anyhow::anyhow!("Invalid char: {}", c))
            })
            .collect::<Result<Vec<u8>, _>>()?; // Collect into a Result<Vec<u8>, Error> then unwrap with ?

        let (idx, value) = n.iter().enumerate().max_by_key(|&(_, &val)| val).unwrap();
        assert_eq!(idx, 0);
        assert_eq!(*value, 9);

        let rest_n = &n[idx + 1..];

        let (idx_2nd, value_2nd) = rest_n
            .iter()
            .enumerate()
            .max_by_key(|&(_, &val)| val)
            .unwrap();
        assert_eq!(idx_2nd, 0);
        assert_eq!(*value_2nd, 8);

        Ok(())
    }

    #[test]
    fn test_find_two_largest_reverse() -> anyhow::Result<()> {
        let n_str = "234234234234278";

        let n: Vec<u8> = n_str
            .chars()
            .map(|c| {
                c.to_digit(10)
                    .map(|d| d as u8) // Convert u32 to u8
                    .ok_or_else(|| anyhow::anyhow!("Invalid char: {}", c))
            })
            .collect::<Result<Vec<u8>, _>>()?; // Collect into a Result<Vec<u8>, Error> then unwrap with ?

        let (idx, value) = n.iter().enumerate().max_by_key(|&(_, &val)| val).unwrap();
        assert_eq!(idx, 14);
        assert_eq!(*value, 8);

        if idx == n.len() - 1 {
            let rev_rest_n = n.iter().rev().collect::<Vec<&u8>>();

            let (idx_2nd, value_2nd) = rev_rest_n[1..]
                .iter()
                .enumerate()
                .max_by_key(|&(_, &val)| val)
                .unwrap();
            assert_eq!(idx_2nd, 0);
            assert_eq!(**value_2nd, 7);
        } else {
            panic!("we shouldn't be here");
        }

        Ok(())
    }
}
