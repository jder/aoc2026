use crate::graph::flood_fill;
#[allow(unused)]
use crate::prelude::*;
use chumsky::{prelude::*, text::*};

type Error<'a> = chumsky::extra::Err<Rich<'a, char, SimpleSpan>>;

#[derive(Clone, Copy)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Translate { from: usize, to: usize },
    Octal,
    Backspace,
}
use Button::*;

impl Button {
    fn apply(&self, value: usize) -> usize {
        match self {
            Append(x) => value * 10 + x,
            Multiply(x) => value * x,
            Divide(x) => value / x,
            Translate { from, to } => format!("{value}")
                .replace(&format!("{from}"), &format!("{to}"))
                .parse()
                .unwrap(),
            Octal => format!("{value:o}").parse().unwrap(),
            Backspace => value / 10,
        }
    }
}

fn number<'a>() -> impl Parser<'a, &'a str, usize, Error<'a>> {
    digits(10).to_slice().map(|ds: &str| ds.parse().unwrap())
}

fn parser<'a>() -> impl Parser<'a, &'a str, Vec<Button>, Error<'a>> {
    choice((
        number()
            .then_ignore(just("->"))
            .then(number())
            .map(|(from, to)| Translate { from, to }),
        number().map(Append),
        just('*').ignore_then(number()).map(Multiply),
        just('/').ignore_then(number()).map(Divide),
        just("oct").to(Octal),
        just("bksp").to(Backspace),
    ))
    .delimited_by(just('['), just(']'))
    .separated_by(whitespace())
    .collect()
}

pub fn part1(input: &str, _is_sample: bool) -> usize {
    let buttons = parser().parse(input).unwrap();

    // This is slightly inefficient because the number of presses
    // is part of the identity of the vertex so we can visit (0, 1) and also (1, 1),
    // and need the final unique call. (Could fix with a custom vertex type.)
    flood_fill(
        (0, 0),
        |&(presses, value)| -> Box<dyn Iterator<Item = (usize, usize)>> {
            if presses == 3 {
                Box::new(None.into_iter())
            } else {
                Box::new(
                    buttons
                        .iter()
                        .map(move |button| (presses + 1, button.apply(value))),
                )
            }
        },
    )
    .iter()
    .map(|(_presses, value)| value)
    .unique()
    .sum()
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    let buttons = parser().parse(input).unwrap();

    flood_fill(0, |&value| {
        buttons.iter().filter_map(move |button| {
            let next = button.apply(value);
            (next < 1_0000).then_some(next)
        })
    })
    .iter()
    .sum()
}
