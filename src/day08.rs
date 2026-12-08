use std::sync::LazyLock;

#[allow(unused)]
use crate::prelude::*;

static REGEX: LazyLock<Regex> = LazyLock::new(|| {
    regex::Regex::new(
        r"Seed: (\w+)
Password start: (\d+)
Password length: (\d+)",
    )
    .unwrap()
});

fn parse(input: &str) -> (&str, usize, usize) {
    let captures = REGEX.captures(input).unwrap();

    (
        captures.get(1).unwrap().as_str(),
        captures.get(2).unwrap().as_str().parse().unwrap(),
        captures.get(3).unwrap().as_str().parse().unwrap(),
    )
}

fn find(input: &str, start: usize, len: usize) -> String {
    let mut blocks = Blocks::new(input);
    ((start - 1)..(start + len - 1))
        .map(|index| blocks.resolve(index))
        .collect()
}

#[derive(Clone, Copy, Debug)]
struct Block {
    start: usize,
    length: usize,
    step_index: Option<usize>,
}

impl Block {
    fn source_for(&self, index: usize) -> usize {
        assert!(index >= self.start && index < self.start + self.length);
        let reversed_index = self.start + self.length - index - 1;
        self.step_index.unwrap() + reversed_index
    }
}

struct Blocks {
    original: Vec<char>,
}

impl Blocks {
    fn new(original: &str) -> Self {
        Self {
            original: original.chars().collect(),
        }
    }

    fn resolve(&mut self, mut index: usize) -> char {
        let mut block = self.block(index);
        while block.step_index.is_some() {
            index = block.source_for(index);
            block = self.block(index)
        }
        self.original[index]
    }

    fn block(&mut self, index: usize) -> Block {
        let b = if index < self.original.len() {
            // original string
            Block {
                start: 0,
                length: self.original.len(),
                step_index: None,
            }
        } else {
            let determinant = 1.0 - 8.0 * self.original.len() as f64 + 8.0 * (index as f64);
            let step_index = ((-1.0 + determinant.sqrt()) / 2.0) as usize;
            let start = self.original.len() + (step_index * (step_index + 1)) / 2;
            let length = step_index + 1;

            Block {
                start,
                length,
                step_index: Some(step_index),
            }
        };
        assert!(b.start <= index && (b.start + b.length) > index);
        b
    }
}

pub fn part1(input: &str, _is_sample: bool) -> String {
    let (original, start, len) = parse(input);
    find(original, start, len)
}

pub fn part2(input: &str, _is_sample: bool) -> String {
    let (original, start, len) = parse(input);
    find(original, start + 100000000000000, len)
}
