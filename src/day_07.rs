use crate::shared::point::Point;
use regex::regex;
use std::collections::HashMap;
use std::ops::Add;

pub fn part_1(input: &str) -> String {
    let mut rules = HashMap::new();
    for definition in parse(input) {
        rules.insert(definition.location, definition.rule);
    }

    fn resolve(
        memo: &mut HashMap<String, Point>,
        rules: &HashMap<String, LocationRule>,
        location: &str,
    ) -> Point {
        if let Some(point) = memo.get(location) {
            *point
        } else {
            let point = match rules.get(location).unwrap() {
                LocationRule::At(point) => *point,
                LocationRule::OffsetFrom(location, offset) => {
                    resolve(memo, rules, location) + *offset
                }
                LocationRule::MidpointOf(location1, location2) => {
                    (resolve(memo, rules, location1) + resolve(memo, rules, location2)) / 2
                }
            };
            memo.insert(location.to_owned(), point);
            point
        }
    }

    let mut memo = HashMap::new();
    let point = resolve(&mut memo, &rules, "SHOVEL");
    format!("{},{}", point.x, point.y)
}

impl Add<Offset> for Point {
    type Output = Point;

    fn add(self, rhs: Offset) -> Self::Output {
        Point {
            x: self.x + rhs.dx,
            y: self.y + rhs.dy,
        }
    }
}

fn parse(input: &str) -> Vec<LocationRuleDefinition> {
    let mut rules = Vec::new();

    regex!("(\\w+) is at (\\d+),(\\d+)")
        .captures_iter(input)
        .for_each(|c| {
            let (_, [l, x, y]) = c.extract();

            rules.push(LocationRuleDefinition {
                location: l.to_owned(),
                rule: LocationRule::At(Point {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                }),
            });
        });

    regex!("(\\w+) is ([+-]\\d+),([+-]\\d+) from (\\w+)")
        .captures_iter(input)
        .for_each(|c| {
            let (_, [l0, dx, dy, l1]) = c.extract();

            rules.push(LocationRuleDefinition {
                location: l0.to_owned(),
                rule: LocationRule::OffsetFrom(
                    l1.to_owned(),
                    Offset {
                        dx: dx.parse().unwrap(),
                        dy: dy.parse().unwrap(),
                    },
                ),
            });
        });

    regex!("(\\w+) is between (\\w+) and (\\w+)")
        .captures_iter(input.trim())
        .for_each(|c| {
            let (_, [l0, l1, l2]) = c.extract();

            rules.push(LocationRuleDefinition {
                location: l0.to_owned(),
                rule: LocationRule::MidpointOf(l1.to_owned(), l2.to_owned()),
            });
        });

    rules
}

struct LocationRuleDefinition {
    location: String,
    rule: LocationRule,
}

enum LocationRule {
    At(Point),
    OffsetFrom(String, Offset),
    MidpointOf(String, String),
}

#[derive(Clone, Copy)]
struct Offset {
    dx: i32,
    dy: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let input = indoc::indoc! {"
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B
        "};
        assert_eq!(part_1(input), "10185,13797");
    }
}
