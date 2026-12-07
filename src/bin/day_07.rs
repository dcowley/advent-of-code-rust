use aoc::day_07::part_1;
use std::fs::read_to_string;

fn main() {
    let input = read_to_string("input/day_07.txt").unwrap();
    println!("Part 1: {}", part_1(&input));
}
