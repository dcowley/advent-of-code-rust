use regex::regex;
use std::collections::HashSet;

pub fn part_1(input: &str) -> usize {
    let buttons: Vec<_> = input.split(" ").collect();
    let mut numbers: HashSet<usize> = HashSet::new();

    fn dfs(buttons: &[&str], numbers: &mut HashSet<usize>, value: usize, depth: usize) {
        numbers.insert(value);
        if depth == 3 {
            return;
        }

        for &button in buttons {
            dfs(buttons, numbers, update(value, button), depth + 1);
        }
    }

    dfs(&buttons, &mut numbers, 0, 0);

    numbers.iter().sum()
}

pub fn part_2(input: &str) -> usize {
    let buttons: Vec<_> = input.split(" ").collect();
    let mut numbers: HashSet<usize> = HashSet::new();

    fn dfs(buttons: &[&str], numbers: &mut HashSet<usize>, value: usize, depth: usize) {
        if value.to_string().len() > 4 || !numbers.insert(value) {
            return;
        }

        for &button in buttons {
            dfs(buttons, numbers, update(value, button), depth + 1);
        }
    }

    dfs(&buttons, &mut numbers, 0, 0);

    numbers.iter().sum()
}

fn update(number: usize, button: &str) -> usize {
    if let Some(a) = regex!("\\[(?<A>\\d)]")
        .captures(button)
        .map(|captures| captures.extract())
        .map(|(_, [a])| a.parse::<usize>().unwrap())
    {
        return (number * 10) + a;
    }

    if let Some(a) = regex!("\\[\\*(\\d)]")
        .captures(button)
        .map(|captures| captures.extract())
        .map(|(_, [a])| a.parse::<usize>().unwrap())
    {
        return number * a;
    }

    if let Some(a) = regex!("\\[/(\\d)]")
        .captures(button)
        .map(|captures| captures.extract())
        .map(|(_, [a])| a.parse::<usize>().unwrap())
    {
        return number / a;
    }

    if let Some((a, b)) = regex!("\\[(\\d)->(\\d)]")
        .captures(button)
        .map(|captures| captures.extract())
        .map(|(_, [a, b])| (a, b))
    {
        return number.to_string().replace(a, b).parse().unwrap();
    }

    if regex!("\\[oct]").is_match(button) {
        return format!("{number:o}").parse().unwrap();
    }

    if regex!("\\[bksp]").is_match(button) {
        return number / 10;
    }

    panic!("No matcher found for {}", button)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(part_1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }
}
