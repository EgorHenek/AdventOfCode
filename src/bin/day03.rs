use anyhow::Result;
use std::fs;

fn main() -> Result<()> {
    let input = fs::read_to_string("inputs/day03.txt")?;

    println!("part1={}", part1(&input));
    println!("part2={}", part2(&input));
    Ok(())
}

fn part1(input: &str) -> usize {
    let lines: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let n = lines.len();
    let mut counter = 0;
    for (row, line) in lines.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            if cell == b'#' {
                counter += (1..n - row.max(col))
                    .filter(|&i| {
                        lines[row + i][col] == b'#'
                            && line[col + i] == b'#'
                            && lines[row + i][col + i] == b'#'
                    })
                    .count()
            }
        }
    }
    counter
}

fn part2(input: &str) -> usize {
    let lines: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let n = lines.len();
    let mut counter = 0;
    for (row, line) in lines.iter().enumerate() {
        for (col, &cell) in line.iter().enumerate() {
            if cell == b'#' {
                for dr in 0..=col.min(n - row - 1) {
                    counter += (1..(n - col).min(n - row - dr))
                        .filter(|&dc| {
                            lines[row + dr][col + dc] == b'#'
                                && lines[row + dc][col - dr] == b'#'
                                && lines[row + dr + dc][col + dc - dr] == b'#'
                        })
                        .count()
                }
            }
        }
    }
    counter
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );
        assert_eq!(
            part1(
                ".#..#
.....
.....
.#..#
....."
            ),
            1
        );
        assert_eq!(
            part1(
                ".....
.....
.##..
.##..
....."
            ),
            1
        );
        assert_eq!(
            part1(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            1
        );
        assert_eq!(
            part1(
                "#..#
.##.
.##.
#..#"
            ),
            2
        );
        assert_eq!(
            part1(
                "#...#
.....
..#.#
.....
#.#.#"
            ),
            2
        );
        assert_eq!(
            part1(
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            ),
            2
        );
        assert_eq!(
            part1(
                ".##..
.##.#
.....
#.##.
..##."
            ),
            2
        );
        assert_eq!(
            part1(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            ),
            5
        );
        assert_eq!(
            part1(
                "#####
#####
#####
#####
#####"
            ),
            30
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );
        assert_eq!(
            part2(
                ".#...
....#
.....
#....
...#."
            ),
            1
        );
        assert_eq!(
            part2(
                "..#..
.....
#...#
.....
..#.."
            ),
            1
        );
        assert_eq!(
            part2(
                "....#..
.......
#......
.......
......#
.......
..#...."
            ),
            1
        );
        assert_eq!(
            part2(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            ),
            6
        );
        assert_eq!(
            part2(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6
        );
        assert_eq!(
            part2(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5
        );
        assert_eq!(
            part2(
                "#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );
    }
}
