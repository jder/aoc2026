#[allow(unused)]
use crate::prelude::*;

const TREE: char = '#';

fn is_tree(c: &Cell<'_, char>) -> bool {
    *c.contents() == TREE
}

pub fn part1(input: &str, _is_sample: bool) -> usize {
    let grid = Grid::new_with_lines(input.lines());

    let origin = grid.cell(point2(0, 0)).unwrap();
    let rows = origin.walk_inclusive(0, 1);
    rows.flat_map(|row| {
        let top_left_candidates = row.walk_inclusive(1, 0).filter(is_tree);

        let top_row_candidates = top_left_candidates.flat_map(|first| {
            first
                .walk(1, 0)
                .filter(is_tree)
                .map(move |second| (first, second))
        });

        top_row_candidates.filter(|(first, second)| {
            let side_length = second.location().x - first.location().x;
            first.offset(0, side_length).as_ref().is_some_and(is_tree)
                && second.offset(0, side_length).as_ref().is_some_and(is_tree)
        })
    })
    .count()
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    todo!()
}
