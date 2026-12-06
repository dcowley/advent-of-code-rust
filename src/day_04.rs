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
        let input = indoc::indoc! {"
            rgbrgbrgbr
            ?rv
            o??v???y
            ??bg?v??
            ??b?????
            ???
        "};
        assert_eq!(part_1(input).unwrap(), 16);
    }

    #[test]
    fn test_part_2() {
        let input = indoc::indoc! {"
            rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r
        "};
        assert_eq!(part_2(input).unwrap(), 16);
    }
}
