use crate::graph::all_pairs_min_distances;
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

pub fn part1(input: &str, _is_sample: bool) -> usize {
    let mut edges = HashMap::<usize, HashSet<usize>>::new();
    for (a, b) in input.lines().flat_map(parse_pairs) {
        edges.entry(a).or_default().insert(b);
        edges.entry(b).or_default().insert(a);
    }

    let distances = all_pairs_min_distances(edges.keys().copied().collect_vec(), |a| {
        edges[a].iter().map(|b| (*b, 1))
    });

    let max_distance = distances.iter().map(|(_a, _b, dist)| dist).max().unwrap();

    let corners = distances
        .iter()
        .filter_map(|(a, _b, dist)| (dist == max_distance).then_some(a))
        .unique()
        .collect_vec();

    debug_assert!(corners.len() == 4);
    debug_assert!(max_distance % 2 == 0);

    *edges
        .keys()
        .find(|vert| {
            corners
                .iter()
                .all(|corner| distances.get(*vert, *corner).unwrap() == max_distance / 2)
        })
        .unwrap()
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    todo!()
}
