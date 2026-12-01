#[allow(unused)]
use crate::prelude::*;

pub fn part1(input: &str, _is_sample: bool) -> usize {
    let runs = input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .sorted()
        .chunk_by(|element| *element);
    runs.into_iter()
        .map(|(element, run)| (element, run.count()))
        .sorted_by_key(|(_, count)| -(*count as isize))
        .take(3)
        .map(|(el, _)| el)
        .product()
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    todo!()
}
