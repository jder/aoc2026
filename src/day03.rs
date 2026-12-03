#[allow(unused)]
use crate::prelude::*;

const TREE: char = '#';

pub fn part1(input: &str, _is_sample: bool) -> usize {
    let grid = Grid::new_with_lines(input.lines());

    let origin = grid.cell(point2(0, 0)).unwrap();
    let row_starts = origin.walk_inclusive(0, 1);
    let row_trees = row_starts.map(|cell| {
        cell.walk_inclusive(1, 0)
            .filter(|cell| *cell.contents() == TREE)
            .collect_vec()
    });
    let candidate_tops = row_trees.flat_map(|row| {
        row.into_iter().flat_map(|first| {
            first
                .walk(1, 0)
                .filter_map(move |second| (*second.contents() == TREE).then_some((first, second)))
        })
    });
    candidate_tops
        .filter(|(first, second)| {
            let side_length = second.location().x - first.location().x;
            first
                .offset(0, side_length)
                .is_some_and(|c| *c.contents() == TREE)
                && second
                    .offset(0, side_length)
                    .is_some_and(|c| *c.contents() == TREE)
        })
        .count()
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    todo!()
}
