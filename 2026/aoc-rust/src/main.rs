use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // let list = [
    //     57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    // ];

    let input = std::io::read_to_string(std::io::stdin())?;

    let mut counts: HashMap<u16, u16> = HashMap::new();

    // lines() also handle \r\n
    for line in input.lines().filter(|l| !l.is_empty()) {
        *counts.entry(line.parse::<u16>()?).or_insert(0) += 1;
    }

    // into_iter vs iter to get owned tuples not references
    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort_by_key(|&(_, v)| v);


    let top3 = &pairs[pairs.len().saturating_sub(3)..];
    println!("{top3:?}");

    let bot3 = &pairs[..3];
    println!("{bot3:?}");

    let top3_total: u64 = top3.iter().map(|&(k, _)| k as u64).product();
    println!("{top3_total}");

    let bot3_total: u64 = bot3.iter().map(|&(k, _)| k as u64).product();
    println!("{bot3_total}");

    Ok(())
}
