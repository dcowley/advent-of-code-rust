use std::collections::{HashMap, HashSet};

pub fn part_1(input: &str) -> i32 {
    let mut connections: HashMap<i32, HashSet<i32>> = HashMap::new();

    input.lines().for_each(|line| {
        if let Some((id, lights)) = line.split_once("-") {
            lights.split(",").for_each(|light| {
                connections
                    .entry(id.parse().unwrap())
                    .or_insert(HashSet::new())
                    .insert(light.parse().unwrap());

                connections
                    .entry(light.parse().unwrap())
                    .or_insert(HashSet::new())
                    .insert(id.parse().unwrap());
            })
        }
    });

    let n = connections.len().isqrt();
    let corner = connections
        .iter()
        .find_map(|(id, neighbours)| {
            if neighbours.len() == 2 {
                Some(id)
            } else {
                None
            }
        })
        .unwrap();

    let corner_neighbours: Vec<i32> = connections[corner].iter().copied().collect();

    let mut grid = vec![vec![0; n]; n];
    grid[0][0] = *corner;
    grid[0][1] = corner_neighbours[0];
    grid[1][0] = corner_neighbours[1];
    grid[1][1] = common_neighbour(&connections, grid[0][1], grid[1][0], *corner);

    for x in 1..n - 1 {
        grid[0][x + 1] = next_neighbour(&connections, grid[0][x], [grid[0][x - 1], grid[1][x]]);
        grid[1][x + 1] = common_neighbour(&connections, grid[0][x + 1], grid[1][x], grid[0][x]);
    }

    for y in 1..n - 1 {
        grid[y + 1][0] = next_neighbour(&connections, grid[y][0], [grid[y - 1][0], grid[y][1]]);

        for x in 1..n {
            let id_top_left = grid[y][x - 1];
            let id_top = grid[y][x];
            let id_left = grid[y + 1][x - 1];

            grid[y + 1][x] = common_neighbour(&connections, id_left, id_top, id_top_left);
        }
    }

    grid[n / 2][n / 2]
}

pub fn part_2(_input: &str) -> &'static str {
    "TODO"
}

fn common_neighbour(
    connections: &HashMap<i32, HashSet<i32>>,
    id1: i32,
    id2: i32,
    parent: i32,
) -> i32 {
    let neighbours1 = connections.get(&id1).unwrap();
    let neighbours2 = connections.get(&id2).unwrap();

    let candidates: Vec<_> = neighbours1
        .intersection(neighbours2)
        .copied()
        .filter(|&id| id != parent)
        .collect();

    match candidates.as_slice() {
        [id] => *id,
        _ => panic!("expected exactly one common neighbor other than parent"),
    }
}

fn next_neighbour(
    connections: &HashMap<i32, HashSet<i32>>,
    id: i32,
    current_neighbours: [i32; 2],
) -> i32 {
    let neighbours = connections.get(&id).unwrap();
    let candidates: Vec<_> = neighbours
        .iter()
        .copied()
        .filter(|candidate| !current_neighbours.contains(candidate))
        .collect();

    match candidates.as_slice() {
        [id] => *id,
        _ => panic!("expected exactly one remaining neighbour"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> &'static str {
        indoc::indoc! {"
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3
        "}
    }

    #[test]
    fn test_part_1() {
        assert_eq!(6, part_1(input()));
    }

    #[test]
    fn test_part_2() {
        assert_eq!("12,22", part_2(input()));
    }
}
