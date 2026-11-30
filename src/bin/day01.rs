use anyhow::Result;
use itertools::Itertools;
use std::{cmp::Reverse, fs};

fn main() -> Result<()> {
    let input = fs::read_to_string("inputs/day01.txt")?;
    let data: Vec<usize> = input.lines().map(|v| v.parse::<usize>().unwrap()).collect();

    println!("part1={}", part1(&data));
    println!("part2={}", part2(&data));
    Ok(())
}

fn solve<K: Ord>(input: &[usize], key: impl Fn(usize) -> K) -> usize {
    input
        .iter()
        .counts()
        .into_iter()
        .k_largest_by_key(3, |(_, count)| key(*count))
        .map(|(id, _)| id)
        .product()
}

fn part1(input: &[usize]) -> usize {
    solve(input, |count| count)
}

fn part2(input: &[usize]) -> usize {
    solve(input, Reverse)
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(&vec![
                57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76
            ]),
            186276
        )
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(&vec![
                57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76
            ]),
            193050
        )
    }
}
