use aoc_rs::{aoc_day_1, aoc_day_2, aoc_day_3};
use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, help = "aoc day")]
    day: String,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let day = args.day;
    match day.as_str() {
        "1" => aoc_day_1::run()?,
        "2" => aoc_day_2::run()?,
        "3" => aoc_day_3::run()?,
        _ => println!("Day {} is not implemented yet!", day),
    }

    Ok(())
}
