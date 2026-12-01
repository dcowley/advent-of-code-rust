use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io;
use std::io::BufRead;
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    let mut counts: HashMap<u32, u16> = HashMap::new();
    for line in read_lines("input/Day01.txt")? {
        let id: u32 = line?.trim().parse()?;
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut entries: Vec<(u32, u16)> = counts.into_iter().collect();
    entries.sort_unstable_by_key(|&(_, count)| count);

    let part1 = take3_product(entries.iter().rev());
    println!("Part 1: {part1}");

    let part2 = take3_product(entries.iter());
    println!("Part 2: {part2}");

    Ok(())
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    Ok(io::BufReader::new(File::open(filename)?).lines())
}

fn take3_product<'a>(iter: impl Iterator<Item = &'a (u32, u16)>) -> u32 {
    iter.take(3).map(|&(id, _)| id).product()
}
