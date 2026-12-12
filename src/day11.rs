#[allow(unused)]
use crate::prelude::*;
use chumsky::{prelude::*, text::*};
use log::info;

use std::range::*;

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
        match self {
            Op::Add(x) => accs.linear_map(|v| v - x),
            Op::SubtractFrom(x) => accs.linear_map(|v| x - v),
        }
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
                    accs.greater_than(x - 1)
                }
            }
            Cond::GreaterThan(x) => {
                if matching {
                    accs.greater_than(x)
                } else {
                    accs.less_than(x + 1)
                }
            }
        }
    }
}

#[derive(Debug)]
struct Nums {
    ranges: Vec<RangeInclusive<Num>>,
}

impl Nums {
    fn new(n: Num) -> Self {
        Self {
            ranges: vec![RangeInclusive::from(n..=n)],
        }
    }

    fn count(&self) -> Num {
        self.ranges.iter().map(|r| r.last - r.start + 1).sum()
    }

    fn greater_than(&self, x: Num) -> Nums {
        self.flat_map(|range| {
            let result: Box<dyn Iterator<Item = RangeInclusive<Num>>> = if x < range.start {
                Box::new([range].into_iter())
            } else if x >= range.last {
                Box::new([].into_iter())
            } else {
                // x >= range.start && x < range.last
                Box::new([RangeInclusive::from((x + 1)..=range.last)].into_iter())
            };
            result
        })
    }

    fn less_than(&self, x: Num) -> Nums {
        self.flat_map(|range| {
            let result: Box<dyn Iterator<Item = RangeInclusive<Num>>> = if x > range.last {
                Box::new([range].into_iter())
            } else if x <= range.start {
                Box::new([].into_iter())
            } else {
                // x > range.start && x <= range.last
                Box::new([RangeInclusive::from(range.start..=(x - 1))].into_iter())
            };
            result
        })
    }

    fn union_ranges(i: impl Iterator<Item = RangeInclusive<Num>>) -> Vec<RangeInclusive<Num>> {
        i.sorted_by_key(|range| range.start)
            .fold(vec![], |mut so_far, range| {
                match (so_far.last_mut(), range) {
                    (None, _) => {
                        so_far.push(range);
                    }
                    (
                        Some(RangeInclusive { last, .. }),
                        RangeInclusive {
                            start: start2,
                            last: last2,
                        },
                    ) => {
                        // we know start <= start2
                        if start2 <= (*last + 1) {
                            // can join these ranges
                            *last = (*last).max(last2);
                        } else {
                            so_far.push(range)
                        }
                    }
                }
                so_far
            })
    }

    fn union(&self, other: &Nums) -> Nums {
        Self {
            ranges: Self::union_ranges(
                self.ranges
                    .iter()
                    .copied()
                    .chain(other.ranges.iter().copied()),
            ),
        }
    }

    fn linear_map(&self, mut f: impl FnMut(Num) -> Num) -> Self {
        self.flat_map(|range| {
            let new_start = f(range.start);
            let new_last = f(range.last);
            if new_start <= new_last {
                [RangeInclusive::from(new_start..=new_last)].into_iter()
            } else {
                [RangeInclusive::from(new_last..=new_start)].into_iter()
            }
        })
    }

    fn flat_map<F, I>(&self, mut f: F) -> Self
    where
        F: FnMut(RangeInclusive<Num>) -> I,
        I: Iterator<Item = RangeInclusive<Num>>,
    {
        let new_ranges = Self::union_ranges(self.ranges.iter().flat_map(|range| f(*range)));

        Self { ranges: new_ranges }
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

pub fn part2(input: &str, _is_sample: bool) -> Num {
    let instructions = parser().parse(input).unwrap();

    let mut accs = Nums::new(2026);
    for i in instructions.iter().rev() {
        info!("reversing {accs:?} via {i:?}");
        accs = i.reverse(accs);
        info!("got {accs:?}");
    }

    accs.count()
}
