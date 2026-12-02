use aoc::day_01::{part_1, part_2};
use std::error::Error;
use std::fs::read_to_string;

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_to_string("input/day_01.txt")?;
    println!("Part 1: {}", part_1(&input)?);
    println!("Part 2: {}", part_2(&input)?);
    Ok(())
}
