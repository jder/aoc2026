use std::iter;

use chumsky::{
    prelude::*,
    text::{ascii::ident, digits, whitespace},
};

#[allow(unused)]
use crate::prelude::*;

type Error<'a> = chumsky::extra::Err<Rich<'a, char, SimpleSpan>>;

enum Location<'a> {
    Absolute(Point2D<isize>),
    Relative(&'a str, Vector2D<isize>),
    Between(&'a str, &'a str),
}

use Location::*;

fn number<'a>() -> impl Parser<'a, &'a str, isize, Error<'a>> {
    choice((one_of("-+").ignored(), empty()))
        .then(digits(10))
        .to_slice()
        .map(|s: &str| s.parse().unwrap())
}

fn coords<'a>() -> impl Parser<'a, &'a str, Vector2D<isize>, Error<'a>> {
    number()
        .then_ignore(just(","))
        .then(number())
        .map(|(x, y)| vec2(x, y))
}

fn parser<'a>() -> impl Parser<'a, &'a str, HashMap<&'a str, Location<'a>>, Error<'a>> {
    choice((
        ident()
            .then_ignore(just(" is at "))
            .then(coords())
            .map(|(name, c)| (name, Absolute(c.to_point()))),
        ident()
            .then_ignore(just(" is "))
            .then(coords())
            .then_ignore(just(" from "))
            .then(ident())
            .map(|((name, offset), source)| (name, Relative(source, offset))),
        ident()
            .then_ignore(just(" is between "))
            .then(ident())
            .then_ignore(just(" and "))
            .then(ident())
            .map(|((name, first), second)| (name, Between(first, second))),
    ))
    .separated_by(whitespace())
    .collect()
}

fn find<'a>(
    locations: &mut HashMap<&'a str, Location<'a>>,
    target: &'a str,
) -> Option<Point2D<isize>> {
    let result = match locations.get(target)? {
        &Absolute(p) => p,
        &Relative(to, offset) => {
            let to_point = find(locations, to)?;
            to_point + offset
        }
        &Between(a, b) => {
            let a = find(locations, a)?;
            let b = find(locations, b)?;
            b + ((a - b) / 2)
        }
    };

    locations.insert(target, Absolute(result));
    Some(result)
}

pub fn part1(input: &str, _is_sample: bool) -> String {
    let mut locations = parser().parse(input).unwrap();
    format!("{:?}", find(&mut locations, "SHOVEL").unwrap())
}

pub fn part2(input: &str, _is_sample: bool) -> String {
    let mut locations = parser().parse(input).unwrap();
    let ids: Vec<_> = locations.keys().copied().collect();
    let reversed: HashMap<_, _> = ids
        .iter()
        .filter_map(|id| Some((find(&mut locations, id)?, id)))
        .collect();

    let x_id = ids
        .iter()
        .max_by_key(|id| {
            let x_directions = [vec2(-1, -1), vec2(1, 1), vec2(-1, 1), vec2(1, -1)];
            x_directions
                .into_iter()
                .map(|dir| {
                    let Some(mut now) = find(&mut locations, id) else {
                        return 0;
                    };
                    iter::from_fn(|| {
                        now = now + dir;
                        Some(now)
                    })
                    .take_while(|loc| reversed.contains_key(loc))
                    .count()
                })
                .min()
        })
        .unwrap();

    format!("{:?}", find(&mut locations, x_id))
}
