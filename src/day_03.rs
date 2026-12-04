use std::collections::HashSet;
use std::ops::Sub;

pub fn part_1(input: &str) -> usize {
    let trees: HashSet<Point> = trees(input);

    let mut squares = HashSet::new();
    trees.iter().enumerate().for_each(|(i, &a)| {
        trees.iter().skip(i + 1).for_each(|&b| {
            if a.x == b.x || a.y == b.y {
                if let Some(corners) = valid_corners(&trees, &a, &b) {
                    squares.insert(corners);
                }
            }
        });
    });

    squares.len()
}

pub fn part_2(input: &str) -> usize {
    let trees: HashSet<Point> = trees(input);

    let mut squares = HashSet::new();
    trees.iter().enumerate().for_each(|(i, &a)| {
        trees.iter().skip(i + 1).for_each(|&b| {
            if let Some(corners) = valid_corners(&trees, &a, &b) {
                squares.insert(corners);
            }
        });
    });

    squares.len()
}

fn trees(input: &str) -> HashSet<Point> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().filter_map(move |(x, ch)| {
                (ch == '#').then_some(Point {
                    x: x as isize,
                    y: y as isize,
                })
            })
        })
        .collect()
}

#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Point {
    x: isize,
    y: isize,
}

impl Sub for Point {
    type Output = Point;

    fn sub(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

fn valid_corners(trees: &HashSet<Point>, a: &Point, b: &Point) -> Option<[Point; 4]> {
    let diff = *b - *a;
    let c = Point {
        x: a.x + diff.y,
        y: a.y - diff.x,
    };
    let d = Point {
        x: b.x + diff.y,
        y: b.y - diff.x,
    };

    if trees.contains(&c) && trees.contains(&d) {
        let mut corners = [*a, *b, c, d];
        corners.sort_unstable();
        Some(corners)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let cases = [
            (
                indoc::indoc! {"
                    #...#
                    .....
                    .....
                    .....
                    #...#
                "},
                1,
            ),
            (
                indoc::indoc! {"
                    .#..#
                    .....
                    .....
                    .#..#
                    .....
                "},
                1,
            ),
            (
                indoc::indoc! {"
                    .....
                    .....
                    .##..
                    .##..
                    .....
                "},
                1,
            ),
            (
                indoc::indoc! {"
                    #.###
                    .##.#
                    ##.##
                    .#.#.
                    .##.#
                "},
                1,
            ),
            (
                indoc::indoc! {"
                    #..#
                    .##.
                    .##.
                    #..#
                "},
                2,
            ),
            (
                indoc::indoc! {"
                    #...#
                    .....
                    ..#.#
                    .....
                    #.#.#
                "},
                2,
            ),
            (
                indoc::indoc! {"
                    #...#..
                    .......
                    ..#...#
                    .......
                    #...#..
                    .......
                    ..#...#
                "},
                2,
            ),
            (
                indoc::indoc! {"
                    .##..
                    .##.#
                    .....
                    #.##.
                    ..##.
                "},
                2,
            ),
            (
                indoc::indoc! {"
                    #.#.#
                    .....
                    #.#.#
                    .....
                    #.#.#
                "},
                5,
            ),
            (
                indoc::indoc! {"
                    #####
                    #####
                    #####
                    #####
                    #####
                "},
                30,
            ),
        ];

        for (input, expected) in cases {
            assert_eq!(part_1(input), expected, "{input}");
        }
    }

    #[test]
    fn test_part_2() {
        let cases = [
            (
                indoc::indoc! {"
                    #...#
                    .....
                    .....
                    .....
                    #...#
                "},
                1,
            ),
            (
                indoc::indoc! {"
                    .#...
                    ....#
                    .....
                    #....
                    ...#.
                "},
                1,
            ),
            (
                indoc::indoc! {"
                    ..#..
                    .....
                    #...#
                    .....
                    ..#..
                "},
                1,
            ),
            (
                indoc::indoc! {"
                    ....#..
                    .......
                    #......
                    .......
                    ......#
                    .......
                    ..#....
                "},
                1,
            ),
            (
                indoc::indoc! {"
                    #..#..#
                    .......
                    .......
                    #..#..#
                    .......
                    .......
                    #..#..#
                "},
                6,
            ),
            (
                indoc::indoc! {"
                    ..#....
                    ....#..
                    .#....#
                    ...#...
                    #....#.
                    ..#....
                    ....#..
                "},
                6,
            ),
            (
                indoc::indoc! {"
                    #.###
                    .##.#
                    ##.##
                    .#.#.
                    .##.#
                "},
                5,
            ),
            (
                indoc::indoc! {"
                    #######
                    #######
                    #######
                    #######
                    #######
                    #######
                    #######
                "},
                196,
            ),
        ];

        for (input, expected) in cases {
            assert_eq!(part_2(input), expected, "{input}");
        }
    }
}
