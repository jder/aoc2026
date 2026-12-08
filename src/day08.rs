#[allow(unused)]
use crate::prelude::*;

fn parse(input: &str) -> (&str, usize, usize) {
    let captures = regex::Regex::new(
        r"Seed: (\w+)
Password start: (\d+)
Password length: (\d+)",
    )
    .unwrap()
    .captures(input)
    .unwrap();

    (
        captures.get(1).unwrap().as_str(),
        captures.get(2).unwrap().as_str().parse().unwrap(),
        captures.get(3).unwrap().as_str().parse().unwrap(),
    )
}

fn find(input: &str, step_index: usize, start: usize, len: usize) -> String {
    if input.len() >= start + len - 1 {
        input[(start - 1)..(start + len - 1)].to_string()
    } else {
        let to_append = &input[step_index..(step_index + step_index + 1)];
        let next: String = input.chars().chain(to_append.chars().rev()).collect();
        find(&next, step_index + 1, start, len)
    }
}

pub fn part1(input: &str, _is_sample: bool) -> String {
    let (original, start, len) = parse(input);
    find(original, 0, start, len)
}

pub fn part2(input: &str, _is_sample: bool) -> String {
    todo!()
}
