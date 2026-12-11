#[allow(unused)]
use crate::prelude::*;

pub fn part1(input: &str, _is_sample: bool) -> usize {
    input
        .split("\n\n")
        .map(|block| {
            let grid = Grid::new_with_lines(block.lines());
            let starts = grid.cells().filter(|c| *c.contents() == '@');
            let ends = grid.cells().filter(|c| *c.contents() == 'S').collect_vec();

            starts
                .map(|start| {
                    let dists = min_distances(start, |c| {
                        c.cardinal_neighbors()
                            .filter(|n| *n.contents() != '#')
                            .map(|c| (c, 1))
                    });
                    let target = ends
                        .iter()
                        .filter(|e| dists.contains_key(e))
                        .singleton()
                        .unwrap();
                    dists[target]
                })
                .sum::<u64>()
        })
        .product::<u64>() as usize
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    todo!()
}
