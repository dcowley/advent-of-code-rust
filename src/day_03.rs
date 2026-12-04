use std::collections::HashSet;
use std::error::Error;

pub fn part_1(input: &str) -> Result<u16, Box<dyn Error>> {
    let trees: HashSet<(isize, isize)> = input
        .lines()
        .enumerate()
        .flat_map(|(y, row)| {
            row.chars()
                .enumerate()
                .filter_map(move |(x, c)| (c == '#').then_some((x as isize, y as isize)))
        })
        .collect();

    let mut squares = HashSet::new();
    trees.iter().enumerate().for_each(|(i, &(x1, y1))| {
        trees.iter().skip(i + 1).for_each(|&(x2, y2)| {
            if x1 == x2 || y1 == y2 {
                let dx = x2 - x1;
                let dy = y2 - y1;

                let c = x1.checked_add(dy).zip(y1.checked_sub(dx));
                let d = x2.checked_add(dy).zip(y2.checked_sub(dx));

                if let (Some(c), Some(d)) = (c, d) {
                    if trees.contains(&c) && trees.contains(&d) {
                        let mut corners = [(x1, y1), (x2, y2), c, d];
                        corners.sort_unstable();
                        squares.insert(corners);
                    }
                }
            }
        });
    });

    Ok(squares.len() as u16)
}

pub fn part_2(_input: &str) -> Result<u16, Box<dyn Error>> {
    todo!()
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
            let i = part_1(input).unwrap();
            assert_eq!(i, expected, "{input}");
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
            assert_eq!(part_2(input).unwrap(), expected, "{input}");
        }
    }
}
