#[allow(unused)]
use crate::prelude::*;
use chumsky::{prelude::*, text::*};

type Error<'a> = chumsky::extra::Err<Rich<'a, char, SimpleSpan>>;

type Num = isize;

#[derive(Debug)]
struct Instruction {
    op: Op,
    cond: Option<Cond>,
}

impl Instruction {
    fn apply(&self, n: Num) -> Num {
        if self.cond.is_none_or(|c| c.apply(n)) {
            self.op.apply(n)
        } else {
            n
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Add(Num),
    SubtractFrom(Num),
}

impl Op {
    fn apply(&self, acc: Num) -> Num {
        match self {
            Op::Add(x) => acc + x,
            Op::SubtractFrom(x) => x - acc,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Cond {
    LessThan(Num),
    GreaterThan(Num),
}

impl Cond {
    fn apply(&self, acc: Num) -> bool {
        match self {
            Cond::LessThan(x) => acc < *x,
            Cond::GreaterThan(x) => acc > *x,
        }
    }
}

fn number<'a>() -> impl Parser<'a, &'a str, Num, Error<'a>> {
    choice((one_of("-+").ignored(), empty()))
        .then(digits(10))
        .to_slice()
        .map(|s: &str| s.parse().unwrap())
}

fn parser<'a>() -> impl Parser<'a, &'a str, Vec<Instruction>, Error<'a>> {
    just("acc = ")
        .ignore_then(choice((
            number().then_ignore(just(" - acc")).map(Op::SubtractFrom),
            just("acc + ").ignore_then(number()).map(Op::Add),
        )))
        .then(choice((
            just(" if acc < ")
                .ignore_then(number())
                .map(|n| Some(Cond::LessThan(n))),
            just(" if acc > ")
                .ignore_then(number())
                .map(|n| Some(Cond::GreaterThan(n))),
            empty().map(|_| None),
        )))
        .map(|(op, cond)| Instruction { op, cond })
        .separated_by(whitespace())
        .collect()
}

pub fn part1(input: &str, _is_sample: bool) -> Num {
    let instructions = parser().parse(input).unwrap();
    let mut acc = 2026;
    for i in instructions {
        acc = i.apply(acc);
    }
    acc
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    todo!()
}
