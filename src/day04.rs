#[allow(unused)]
use crate::prelude::*;

#[derive(Clone, Copy, PartialEq)]
struct Color(char);

fn color(c: char) -> Option<Color> {
    match c {
        '?' => None,
        _ => Some(Color(c)),
    }
}

fn can_emit(output: &[Option<Color>], len: usize) -> bool {
    let mut program = vec![None; len];
    for (index, out) in output.iter().enumerate() {
        let target = &mut program[index % len];
        *target = match (*target, out) {
            (None, _) => *out,
            (Some(x), None) => Some(x),
            (Some(x), Some(y)) if x == *y => Some(x),
            _ => return false,
        }
    }
    true
}

pub fn part1(input: &str, _is_sample: bool) -> usize {
    input
        .lines()
        .map(|line| {
            let colors = line.chars().map(color).collect_vec();
            (1..).find(|len| can_emit(&colors, *len)).unwrap()
        })
        .sum()
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    let colors = input
        .lines()
        .flat_map(|line| line.chars().map(color))
        .collect_vec();

    (1..).find(|len| can_emit(&colors, *len)).unwrap()
}
