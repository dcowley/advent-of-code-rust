use aoc::day_06::{part_1, part_2};
use aoc::shared::point::Point;
use std::collections::HashMap;
use std::fs::read_to_string;

fn main() {
    let input = read_to_string("input/day_06.txt").unwrap();
    println!("Part 1: {}", part_1(&input));

    let mut anchors: HashMap<i32, Point> = HashMap::new();
    anchors.insert(1, Point { x: 47, y: 30 });
    anchors.insert(2, Point { x: 29, y: 59 });
    anchors.insert(3, Point { x: 56, y: 35 });

    println!("Part 2: {}", part_2(&input, anchors, 2026));
}
