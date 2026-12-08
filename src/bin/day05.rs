use anyhow::Result;
use std::{
    collections::{HashSet, VecDeque},
    fs,
};

#[derive(Debug, PartialEq)]
pub enum Ops {
    Oct,
    Bksp,
    Replace { a: u8, b: u8 },
    Divide(u8),
    Multiplies(u8),
    Append(u8),
}

impl From<&str> for Ops {
    fn from(value: &str) -> Self {
        match value {
            "oct" => Self::Oct,
            "bksp" => Self::Bksp,
            _ => {
                if let Some(n) = value.strip_prefix("*") {
                    Self::Multiplies(n.parse().unwrap())
                } else if let Some(n) = value.strip_prefix("/") {
                    Self::Divide(n.parse().unwrap())
                } else if let Some((a, b)) = value.split_once("->") {
                    Self::Replace {
                        a: a.parse().unwrap(),
                        b: b.parse().unwrap(),
                    }
                } else {
                    Self::Append(value.parse().unwrap())
                }
            }
        }
    }
}

impl Ops {
    fn run(&self, value: usize) -> usize {
        match *self {
            Self::Bksp => value / 10,
            Self::Oct => format!("{value:o}").parse().unwrap(),
            Self::Replace { a, b } => format!("{value}")
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Self::Divide(a) => value / a as usize,
            Self::Multiplies(a) => value * a as usize,
            Self::Append(a) => value * 10 + a as usize,
        }
    }
}

fn main() -> Result<()> {
    let input = fs::read_to_string("inputs/day05.txt")?;
    let data: Vec<&str> = input
        .lines()
        .next()
        .unwrap()
        .split(" ")
        .filter(|v| !v.is_empty())
        .map(|v| v.strip_prefix("[").unwrap().strip_suffix("]").unwrap())
        .collect();

    println!("part1={}", part1(&data));
    println!("part2={}", part2(&data));
    Ok(())
}

fn solve(ops: &[Ops], max_depth: usize, max_value: usize) -> usize {
    let mut visited = HashSet::from([0]);
    let mut queue = VecDeque::from([(0, 0)]);

    while let Some((value, depth)) = queue.pop_front() {
        if depth == max_depth {
            break;
        }

        for new_value in ops.iter().map(|op| op.run(value)) {
            if new_value <= max_value && visited.insert(new_value) {
                queue.push_back((new_value, depth + 1));
            }
        }
    }

    visited.into_iter().sum()
}

fn part1(input: &[&str]) -> usize {
    let ops: Vec<_> = input.iter().map(|op| Ops::from(*op)).collect();
    solve(&ops, 3, usize::MAX)
}

fn part2(input: &[&str]) -> usize {
    let ops: Vec<_> = input.iter().map(|op| Ops::from(*op)).collect();
    solve(&ops, usize::MAX, 9999)
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_process() {
        assert_eq!(Ops::Append(3).run(0), 3);
        assert_eq!(Ops::Append(3).run(3), 33);

        assert_eq!(Ops::Multiplies(11).run(0), 0);
        assert_eq!(Ops::Multiplies(11).run(123), 1353);

        assert_eq!(Ops::Divide(7).run(118), 16);
        assert_eq!(Ops::Divide(7).run(16), 2);

        assert_eq!(Ops::Replace { a: 1, b: 8 }.run(101), 808);
        assert_eq!(Ops::Replace { a: 0, b: 8 }.run(0), 8);

        assert_eq!(Ops::Oct.run(123), 173);

        assert_eq!(Ops::Bksp.run(26), 2);
        assert_eq!(Ops::Bksp.run(2), 0);
    }

    #[test]
    fn test_parse() {
        assert_eq!(Ops::from("9"), Ops::Append(9));
        assert_eq!(Ops::from("*9"), Ops::Multiplies(9));
        assert_eq!(Ops::from("/2"), Ops::Divide(2));
        assert_eq!(Ops::from("1->9"), Ops::Replace { a: 1, b: 9 });
        assert_eq!(Ops::from("oct"), Ops::Oct);
        assert_eq!(Ops::from("bksp"), Ops::Bksp);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&["9", "*9", "/2", "1->9", "oct", "bksp"]), 4268)
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&["9", "*9", "/2", "1->9", "oct", "bksp"]), 35332647)
    }
}
