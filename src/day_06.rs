use std::collections::{HashMap, HashSet};
use std::ops::{Mul, Sub};
use strum::{EnumIter, IntoEnumIterator};

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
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

impl Mul<Point> for i32 {
    type Output = Point;

    fn mul(self, rhs: Point) -> Self::Output {
        Point {
            x: rhs.x * self,
            y: rhs.y * self,
        }
    }
}

pub fn part_1(input: &str) -> i32 {
    let grid = solve(input);
    let n = grid.len();

    grid[n / 2][n / 2]
}

pub fn part_2(_input: &str, anchors: HashMap<i32, Point>, target: i32) -> String {
    let grid = solve(_input);

    let mut positions: HashMap<i32, Point> = HashMap::new();
    grid.iter().enumerate().for_each(|(y, row)| {
        row.iter().enumerate().for_each(|(x, id)| {
            if [1, 2, 3, target].contains(id) {
                positions.insert(
                    *id,
                    Point {
                        x: x as i32,
                        y: y as i32,
                    },
                );
            }
        })
    });

    let g1 = positions.get(&1).unwrap();
    let g2 = positions.get(&2).unwrap();
    let g3 = positions.get(&3).unwrap();
    let gn = positions.get(&target).unwrap();

    let w1 = anchors.get(&1).unwrap();
    let w2 = anchors.get(&2).unwrap();
    let w3 = anchors.get(&3).unwrap();

    let dg = *g2 - *g1;
    let dw = *w2 - *w1;

    for orientation in Orientation::iter() {
        let r = orientation.apply(dg);

        let scale = if r.x != 0 && dw.x % r.x == 0 {
            dw.x / r.x
        } else if r.y != 0 && dw.y % r.y == 0 {
            dw.y / r.y
        } else {
            continue;
        };

        if scale > 0 && dw == scale * r {
            let translation = *w1 - (scale * orientation.apply(*g1));

            let transform = AffineTransform {
                orientation,
                scale,
                translation,
            };

            if transform.apply(*g3) == *w3 {
                let wn = transform.apply(*gn);
                return format!("{},{}", wn.x, wn.y);
            }
        }
    }

    panic!()
}

fn solve(input: &str) -> Vec<Vec<i32>> {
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

    grid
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

#[derive(Clone, Copy, EnumIter)]
enum Orientation {
    Identity,
    ReflectXAxis,
    ReflectYAxis,
    ReflectDiagonal,
    ReflectAntidiagonal,
    Rotate180,
    RotateClockwise,
    RotateAnticlockwise,
}

impl Orientation {
    fn apply(self, point: Point) -> Point {
        let Point { x, y } = point;

        match self {
            Orientation::Identity => Point { x, y },
            Orientation::ReflectXAxis => Point { x, y: -y },
            Orientation::ReflectYAxis => Point { x: -x, y },
            Orientation::ReflectDiagonal => Point { x: y, y: x },
            Orientation::ReflectAntidiagonal => Point { x: -y, y: -x },
            Orientation::Rotate180 => Point { x: -x, y: -y },
            Orientation::RotateClockwise => Point { x: y, y: -x },
            Orientation::RotateAnticlockwise => Point { x: -y, y: x },
        }
    }
}

#[derive(Clone, Copy)]
struct AffineTransform {
    orientation: Orientation,
    scale: i32,
    translation: Point,
}

impl AffineTransform {
    fn apply(self, point: Point) -> Point {
        let Point { x, y } = self.orientation.apply(point);

        Point {
            x: self.translation.x + self.scale * x,
            y: self.translation.y + self.scale * y,
        }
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
        let mut anchors: HashMap<i32, Point> = HashMap::new();
        anchors.insert(1, Point { x: 11, y: 20 });
        anchors.insert(2, Point { x: 10, y: 22 });
        anchors.insert(3, Point { x: 12, y: 20 });

        assert_eq!("12,22", part_2(input(), anchors, 7));
    }
}
