use std::collections::HashSet;

pub fn part_1(input: &str) -> usize {
    let trees: HashSet<(isize, isize)> = trees(input);

    let mut squares = HashSet::new();
    trees.iter().enumerate().for_each(|(i, &a)| {
        trees.iter().skip(i + 1).for_each(|&b| {
            if a.0 == b.0 || a.1 == b.1 {
                if let Some(corners) = valid_corners(&trees, a, b) {
                    squares.insert(corners);
                }
            }
        });
    });

    squares.len()
}

pub fn part_2(input: &str) -> usize {
    let trees: HashSet<(isize, isize)> = trees(input);

    let mut squares = HashSet::new();
    trees.iter().enumerate().for_each(|(i, &a)| {
        trees.iter().skip(i + 1).for_each(|&b| {
            if let Some(corners) = valid_corners(&trees, a, b) {
                squares.insert(corners);
            }
        });
    });

    squares.len()
}

fn trees(input: &str) -> HashSet<(isize, isize)> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(x, ch)| (ch == '#').then_some((x as isize, y as isize)))
        })
        .collect()
}

fn valid_corners(
    trees: &HashSet<(isize, isize)>,
    a: (isize, isize),
    b: (isize, isize),
) -> Option<[(isize, isize); 4]> {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;

    let c = (a.0 + dy, a.1 - dx);
    let d = (b.0 + dy, b.1 - dx);

    if trees.contains(&c) && trees.contains(&d) {
        let mut corners = [a, b, c, d];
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
