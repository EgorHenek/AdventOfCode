use anyhow::Result;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

fn main() -> Result<()> {
    let input = fs::read_to_string("inputs/day06.txt")?;
    let data: Vec<(usize, Vec<usize>)> = input
        .lines()
        .map(|l| {
            let line: Vec<&str> = l.split("-").collect();
            let root = line[0].parse().unwrap();
            let descedants = line[1].split(",").map(|d| d.parse().unwrap()).collect();
            (root, descedants)
        })
        .collect();

    println!("part1={}", part1(&data));
    let (x, y) = part2(&data, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026);
    println!("part2={x},{y}");
    Ok(())
}

fn part1(input: &[(usize, Vec<usize>)]) -> usize {
    let mut roots: HashMap<usize, HashSet<usize>> = HashMap::new();
    for (root, descedants) in input {
        roots.entry(*root).or_default().extend(descedants);
        for descedant in descedants {
            roots.entry(*descedant).or_default().insert(*root);
        }
    }

    let boundary_evergreen = roots.iter().filter(|(_, v)| v.len() < 4).map(|(k, _)| *k);
    let mut visited: HashSet<usize> = boundary_evergreen.clone().collect();
    let mut queue: VecDeque<usize> = boundary_evergreen.collect();
    let mut last = 0;
    while let Some(node) = queue.pop_front() {
        last = node;
        for neigbour in roots.get(&node).unwrap() {
            if !visited.contains(neigbour) {
                visited.insert(*neigbour);
                queue.push_back(*neigbour);
            }
        }
    }

    last
}

fn bfs(graph: &HashMap<usize, HashSet<usize>>, start: usize) -> HashMap<usize, isize> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        for &neighbour in &graph[&node] {
            if let std::collections::hash_map::Entry::Vacant(e) = dist.entry(neighbour) {
                e.insert(d + 1);
                queue.push_back(neighbour);
            }
        }
    }
    dist
}

fn part2(
    input: &[(usize, Vec<usize>)],
    anchors: [(usize, (usize, usize)); 3],
    target: usize,
) -> (usize, usize) {
    let mut roots: HashMap<usize, HashSet<usize>> = HashMap::new();
    for (root, descedants) in input {
        roots.entry(*root).or_default().extend(descedants);
        for descedant in descedants {
            roots.entry(*descedant).or_default().insert(*root);
        }
    }

    let n = roots.len().isqrt() as isize;
    let corner_a = *roots.iter().find(|(_, v)| v.len() == 2).unwrap().0;
    let dist_a = bfs(&roots, corner_a);
    let corner_b = *roots
        .iter()
        .find(|(k, v)| v.len() == 2 && dist_a[k] == n - 1)
        .unwrap()
        .0;
    let dist_b = bfs(&roots, corner_b);

    let local = |id: usize| -> (isize, isize) {
        let da = dist_a[&id];
        let db = dist_b[&id];
        ((da + db - (n - 1)) / 2, (da - db + (n - 1)) / 2)
    };

    let transforms: [fn((isize, isize)) -> (isize, isize); 8] = [
        |(r, c)| (r, c),
        |(r, c)| (r, -c),
        |(r, c)| (-r, c),
        |(r, c)| (-r, -c),
        |(r, c)| (c, r),
        |(r, c)| (c, -r),
        |(r, c)| (-c, r),
        |(r, c)| (-c, -r),
    ];

    let (a0_id, (a0_x, a0_y)) = anchors[0];
    for transform in transforms {
        let (tx0, ty0) = transform(local(a0_id));
        let dx = a0_x as isize - tx0;
        let dy = a0_y as isize - ty0;

        if anchors.iter().all(|&(id, (x, y))| {
            let (tx, ty) = transform(local(id));
            tx + dx == x as isize && ty + dy == y as isize
        }) {
            let (tx, ty) = transform(local(target));
            return ((tx + dx) as usize, (ty + dy) as usize);
        }
    }

    unreachable!("No valid orientation found")
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(&[
                (7, [8].to_vec()),
                (6, [9, 8].to_vec()),
                (1, [4, 6].to_vec()),
                (5, [7, 6, 2].to_vec()),
                (9, [2, 4].to_vec()),
                (3, [1].to_vec()),
                (8, [3].to_vec())
            ]),
            6
        )
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(
                &[
                    (7, [8].to_vec()),
                    (6, [9, 8].to_vec()),
                    (1, [4, 6].to_vec()),
                    (5, [7, 6, 2].to_vec()),
                    (9, [2, 4].to_vec()),
                    (3, [1].to_vec()),
                    (8, [3].to_vec())
                ],
                [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))],
                7
            ),
            (12, 22)
        )
    }
}
