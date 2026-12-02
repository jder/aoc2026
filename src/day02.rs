#[allow(unused)]
use crate::prelude::*;

static COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn distance(from: usize, to: usize) -> usize {
    let raw = (to as isize) - (from as isize);
    let non_negative = raw.rem_euclid(COLORS.len() as isize) as usize;
    if non_negative == 0 {
        COLORS.len()
    } else {
        non_negative
    }
}

pub fn part1(input: &str, _is_sample: bool) -> usize {
    let values = input
        .chars()
        .map(|c| COLORS.iter().position(|color| *color == c).unwrap());

    values
        .fold((0, 0), |(now, total), next| {
            (next, total + distance(now, next))
        })
        .1
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    let mut counts = input
        .chars()
        .map(|c| COLORS.iter().position(|color| *color == c).unwrap())
        .counts();

    let mut now = 0;
    let mut total = 0;
    while !counts.is_empty() {
        let best = *counts
            .keys()
            .max_by_key(|option| distance(now, **option))
            .unwrap();
        total += distance(now, best);
        total += (counts.remove(&best).unwrap() - 1) * COLORS.len();
        now = best;
    }
    total
}
