#[allow(unused)]
use crate::prelude::*;

fn parse_pairs(line: &str) -> impl Iterator<Item = (usize, usize)> {
    let (first, rest) = line.split_once("-").unwrap();
    let first = first.parse().unwrap();
    rest.split(',').map(move |second| {
        let second = second.parse().unwrap();
        (first, second)
    })
}

fn distances_from(v: usize, edges: &HashMap<usize, Vec<usize>>) -> HashMap<usize, u64> {
    min_distances(v, |a| edges[a].iter().map(|b| (*b, 1)))
}

pub fn part1(input: &str, _is_sample: bool) -> usize {
    let mut edges = HashMap::<usize, Vec<usize>>::new();
    for (a, b) in input.lines().flat_map(parse_pairs) {
        let a_edges = edges.entry(a).or_default();
        if !a_edges.contains(&b) {
            a_edges.push(b);
        }

        let b_edges = edges.entry(b).or_default();
        if !b_edges.contains(&a) {
            b_edges.push(a);
        }
    }

    // We pick a random vertex and ask for min distances. The furthest will be a corner
    // because they are all taxicab distances.
    let corner_a = *distances_from(*edges.keys().next().unwrap(), &edges)
        .iter()
        .max_by_key(|(_v, dist)| *dist)
        .unwrap()
        .0;

    // Find distances from this corner to find opposite corner
    let from_corner_a = distances_from(corner_a, &edges);
    let (&_corner_b, max_distance) = from_corner_a.iter().max_by_key(|(_v, dist)| *dist).unwrap();

    // Center line (diagonally separating corner_a and corner_b) is max_distance / 2 from both corners
    let diag_verts = from_corner_a
        .iter()
        .filter_map(|(v, dist)| (*dist == max_distance / 2).then_some(*v))
        .collect_vec();

    // We can distinguish the remaining 2 corners in that set by having 2 neighbors (everything else will have 4).
    let candidate_corners = diag_verts
        .iter()
        .filter(|v| edges[v].len() == 2)
        .collect_vec();

    let corner_c = **candidate_corners.first().unwrap();

    // Finally, center is max_distance/2 from corner_c also.
    let from_corner_c = distances_from(corner_c, &edges);
    *diag_verts
        .iter()
        .filter(|v| from_corner_c[v] == max_distance / 2)
        .singleton()
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    todo!()
}
