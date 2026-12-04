use anyhow::Result;
use std::fs;

fn main() -> Result<()> {
    let input = fs::read_to_string("inputs/day04.txt")?;
    let data: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();

    println!("part1={}", part1(&data));
    println!("part2={}", part2(&data));
    Ok(())
}

fn is_valid_period(barcode: &str, k: usize) -> bool {
    (0..k).all(|i| {
        let mut chars = barcode.bytes().skip(i).step_by(k).filter(|c| *c != b'?');

        match chars.next() {
            Some(pivot) => chars.all(|c| c == pivot),
            None => true,
        }
    })
}

fn part1(input: &[&str]) -> usize {
    input
        .iter()
        .map(|line| {
            (1..=line.len())
                .find(|k| is_valid_period(line, *k))
                .unwrap_or(0)
        })
        .sum()
}

fn part2(input: &[&str]) -> usize {
    let line = input.join("");

    (1..=line.len())
        .find(|k| is_valid_period(&line, *k))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(&[
                "rgbrgbrgbr",
                "?rv",
                "o??v???y",
                "??bg?v??",
                "??b?????",
                "???"
            ]),
            16
        )
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part1(&[
                "rgbrgbrgbr",
                "?rv",
                "o??v???y",
                "??bg?v??",
                "??b?????",
                "???"
            ]),
            16
        )
    }

    #[test]
    fn test_is_valid_period() {
        assert!(!is_valid_period("rgbrgbrgbr", 1));
        assert!(!is_valid_period("rgbrgbrgbr", 2));
        assert!(is_valid_period("rgbrgbrgbr", 3));

        assert!(!is_valid_period("?rv", 1));
        assert!(is_valid_period("?rv", 2));
    }
}
