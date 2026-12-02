use std::collections::HashMap;
use std::error::Error;

pub fn part_1(input: &str) -> Result<u32, Box<dyn Error>> {
    let ids = sorted_id_counts(input)?;

    Ok(take3_product(ids.iter().rev()))
}

fn sorted_id_counts(input: &str) -> Result<Vec<(u32, u16)>, Box<dyn Error>> {
    let mut counts = HashMap::new();

    for line in input.lines() {
        let id = line.trim().parse()?;
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|&(id, count)| (count, id));
    Ok(entries)
}

fn take3_product<'a>(iter: impl Iterator<Item = &'a (u32, u16)>) -> u32 {
    iter.take(3).map(|&(id, _)| id).product()
}

pub fn part_2(input: &str) -> Result<u32, Box<dyn Error>> {
    let ids = sorted_id_counts(input)?;

    Ok(take3_product(ids.iter()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> &'static str {
        indoc::indoc! {"
            57
            57
            55
            57
            76
            78
            57
            45
            43
            78
            43
            76
            43
            78
            57
            45
            57
            76
            43
            43
            76
        "}
    }

    #[test]
    fn test_part_1() {
        let input = input();
        assert_eq!(part_1(input).unwrap(), 186276);
    }

    #[test]
    fn test_part_2() {
        let input = input();
        assert_eq!(part_2(input).unwrap(), 193050);
    }
}
