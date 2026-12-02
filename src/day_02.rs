use std::error::Error;

const WAYPOINTS: &str = "roygbv";

pub fn part_1(input: &str) -> Result<u32, Box<dyn Error>> {
    let mut position: usize = 0;
    let mut distance = 0;

    for c in input.chars() {
        let target = waypoint_index(c)?;
        distance += step_distance(position, target);
        position = target;
    }

    Ok(u32::try_from(distance)?)
}

pub fn part_2(input: &str) -> Result<u32, Box<dyn Error>> {
    let mut targets: Vec<usize> = input
        .chars()
        .map(waypoint_index)
        .collect::<Result<_, _>>()?;

    let len = WAYPOINTS.len();
    targets.sort_unstable_by_key(|&target| (len - target) % len);

    let mut position: usize = 0;
    let mut distance: usize = 0;

    for target in targets {
        distance += step_distance(position, target);
        position = target;
    }

    Ok(u32::try_from(distance)?)
}

fn waypoint_index(c: char) -> Result<usize, Box<dyn Error>> {
    WAYPOINTS
        .find(c)
        .ok_or(format!("Waypoint {c} not found!").into())
}

fn step_distance(position: usize, target: usize) -> usize {
    if target == position {
        WAYPOINTS.len()
    } else {
        (WAYPOINTS.len() + target - position) % WAYPOINTS.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        assert_eq!(part_1("obbvb").unwrap(), 16);
        assert_eq!(part_1("roygbv").unwrap(), 11);
        assert_eq!(part_1("vbgyor").unwrap(), 30);
        assert_eq!(part_1("vvvvvv").unwrap(), 35);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("rybryb").unwrap(), 32);
        assert_eq!(part_2("vrvbvg").unwrap(), 33);
        assert_eq!(part_2("groovyyoyo").unwrap(), 55);
        assert_eq!(part_2("roygbvroygbvroygbv").unwrap(), 103);
    }
}
