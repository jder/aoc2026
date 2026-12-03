#[allow(unused)]
use crate::prelude::*;

const TREE: char = '#';

fn is_tree(c: &Cell<'_, char>) -> bool {
    *c.contents() == TREE
}

pub fn part1(input: &str, _is_sample: bool) -> usize {
    let grid = Grid::new_with_lines(input.lines());

    let top_row_candidates = grid.cells().filter(is_tree).flat_map(|first| {
        first
            .walk(EAST)
            .filter(is_tree)
            .map(move |second| (first, second))
    });

    top_row_candidates
        .filter(|(first, second)| {
            let side_length = second.location().x - first.location().x;
            let to_bottom_row = vec2(0, side_length);
            first.offset(to_bottom_row).as_ref().is_some_and(is_tree)
                && second.offset(to_bottom_row).as_ref().is_some_and(is_tree)
        })
        .count()
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    let grid = Grid::new_with_lines(input.lines());

    let top_line_candidates = grid.cells().filter(is_tree).flat_map(|first| {
        // For each tree we look for candidate pairs forming a top line which are
        // rotated >= 0 and < 90 degrees. Over 90 degree rotations will get counted with a different
        // "top left corner" starting point.
        first
            .walk_inclusive(SOUTH)
            .flat_map(move |later_row_start| {
                later_row_start
                    .walk(EAST) // Not inclusive because we want < 90 degrees.
                    .filter(is_tree)
                    .filter_map(move |second| (first != second).then(|| (first, second)))
            })
    });

    top_line_candidates
        .filter(|(first, second)| {
            let line_offset = second.location() - first.location();
            // Given the vector of our top line, rotate it 90 degrees to find the location of the other two points.
            let rotated_offset = vec2(-line_offset.y, line_offset.x);

            first.offset(rotated_offset).as_ref().is_some_and(is_tree)
                && second.offset(rotated_offset).as_ref().is_some_and(is_tree)
        })
        .count()
}
