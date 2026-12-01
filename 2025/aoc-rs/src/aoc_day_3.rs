pub fn run() -> anyhow::Result<()> {
    // let path = Path::new("inputs/d3.txt");
    // let contents = crate::read_file_contents(path)?;
    // let result = find_password(parse_lines(&contents).as_slice());

    // println!("The answer to part 1 is: {}", result);

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    #[test]
    fn test_find_two_largest() -> anyhow::Result<()> {
        let n = "987654321111111";

        let mut pair = HashSet::new();

        // Rust strings are UTF-8, so characters can be 1 to 4 bytes. Accessing a string by an integer index (string[i])
        // is forbidden because it's ambiguous—it's unclear if you want a byte or a character, and an index could
        // point to the middle of a multi-byte character, leading to corrupted data. Rust prevents this for safety.
        for c in n.chars() {
            // `to_digit(10)` parses the character in base 10, returning an Option<u32>.
            // This is the idiomatic way to convert a numeric char to a number.
            let d = c
                .to_digit(10).map(|d_u32| d_u32 as u8)
                .ok_or_else(|| anyhow::anyhow!("Invalid character {c}"))?;

            if pair.len() < 2 {
                pair.insert(d);
                continue;
            }

            let min = pair
                .iter()
                .min()
                .ok_or_else(|| anyhow::anyhow!("Could not find min"))?;

            if d > *min {
                pair.remove(&d);
                pair.insert(d);
            }
        }

        assert_eq!(pair.iter().sum::<u8>(), 17);

        Ok(())
    }
}
