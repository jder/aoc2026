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

    fn reverse(&self, n: Nums) -> Nums {
        let before_op = self.op.reverse(&n);
        if let Some(c) = self.cond {
            let true_branch = c.filter(&before_op, true);
            let false_branch = c.filter(&n, false);
            true_branch.union(&false_branch)
        } else {
            before_op
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Add(Num),
    SubtractFrom(Num),
}

impl Op {
    fn apply(self, acc: Num) -> Num {
        match self {
            Op::Add(x) => acc + x,
            Op::SubtractFrom(x) => x - acc,
        }
    }

    fn reverse(self, accs: &Nums) -> Nums {
        todo!()
    }
}

#[derive(Debug, Clone, Copy)]
enum Cond {
    LessThan(Num),
    GreaterThan(Num),
}

impl Cond {
    fn apply(self, acc: Num) -> bool {
        match self {
            Cond::LessThan(x) => acc < x,
            Cond::GreaterThan(x) => acc > x,
        }
    }

    fn filter(self, accs: &Nums, matching: bool) -> Nums {
        match self {
            Cond::LessThan(x) => {
                if matching {
                    accs.less_than(x)
                } else {
                    accs.greater_than(x)
                }
            }
            Cond::GreaterThan(x) => {
                if matching {
                    accs.greater_than(x)
                } else {
                    accs.less_than(x)
                }
            }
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

use std::range::*;

#[derive(Debug)]
struct Nums {
    ranges: Vec<Range<Num>>,
}

impl Nums {
    fn new(n: Num) -> Self {
        Self {
            ranges: vec![Range::from(n..n + 1)],
        }
    }

    fn count(&self) -> Num {
        self.ranges.iter().map(|r| r.end - r.start).sum()
    }

    fn greater_than(&self, x: Num) -> Nums {
        todo!()
    }

    fn less_than(&self, x: Num) -> Nums {
        todo!()
    }

    fn union(&self, other: &Nums) -> Nums {
        todo!()
    }
}

pub fn part2(input: &str, _is_sample: bool) -> Num {
    let instructions = parser().parse(input).unwrap();

    let mut accs = Nums::new(2026);
    for i in instructions.iter().rev() {
        accs = i.reverse(accs);
    }

    accs.count()
}
