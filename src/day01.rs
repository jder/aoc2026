#[allow(unused)]
use crate::prelude::*;

fn solve(input: &str, most_common: bool) -> usize {
    let runs = input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .sorted()
        .chunk_by(|element| *element);
    runs.into_iter()
        .map(|(element, run)| (element, run.count()))
        .sorted_by_key(|(_, count)| {
            let count = *count as isize;
            if most_common { -count } else { count }
        })
        .take(3)
        .map(|(el, _)| el)
        .product()
}

pub fn part1(input: &str, _is_sample: bool) -> usize {
    solve(input, true)
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    solve(input, false)
}
