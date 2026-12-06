use aoc::day_06::{part_1, part_2};
use std::fs::read_to_string;

fn main() {
    let input = read_to_string("input/day_06.txt").unwrap();
    println!("Part 1: {}", part_1(&input));
    println!("Part 2: {}", part_2(&input));
}
