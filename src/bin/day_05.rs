use aoc::day_05;
use std::error::Error;
use std::fs::read_to_string;

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_to_string("input/day_05.txt")?;
    println!("Part 1: {}", day_05::part_1(&input));
    println!("Part 2: {}", day_05::part_2(&input));
    Ok(())
}
