use anyhow::Result;
use itertools::Itertools;
use std::fs;

fn main() -> Result<()> {
    let input = fs::read_to_string("inputs/day02.txt")?;
    let program = input.lines().last().unwrap();

    println!("part1={}", part1(program));
    println!("part2={}", part2(program));
    Ok(())
}

fn part1(program: &str) -> usize {
    let mut route = "roygbv".bytes().cycle().skip(1);
    program
        .bytes()
        .map(|target| route.position(|color| color == target).unwrap() + 1)
        .sum()
}

fn part2(program: &str) -> usize {
    let sorted_program: String = program
        .chars()
        .sorted_by_key(|&c| "rvbgyo".find(c).unwrap())
        .collect();
    part1(&sorted_program)
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb",), 16);
        assert_eq!(part1("roygbv",), 11);
        assert_eq!(part1("vbgyor",), 30);
        assert_eq!(part1("vvvvvv",), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
