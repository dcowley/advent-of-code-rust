use std::error::Error;

pub fn part_1(_input: &str) -> Result<u32, Box<dyn Error>> {
    todo!()
}

pub fn part_2(_input: &str) -> Result<u32, Box<dyn Error>> {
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
            assert_eq!(part_1(input).unwrap(), expected, "{input}");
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
