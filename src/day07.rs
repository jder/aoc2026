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
    let positions: Vec<_> = ids
        .iter()
        .filter_map(|id| find(&mut locations, id))
        .collect();

    let origin: euclid::Point2D<isize, euclid::UnknownUnit> = point2(
        positions.iter().map(|p| p.x).min().unwrap(),
        positions.iter().map(|p| p.y).min().unwrap(),
    );
    let max: euclid::Point2D<isize, euclid::UnknownUnit> = point2(
        positions.iter().map(|p| p.x).max().unwrap(),
        positions.iter().map(|p| p.y).max().unwrap(),
    );

    let mut grid = Grid::new(
        ' ',
        (max.x - origin.x) as usize / 100 + 1,
        (max.y - origin.y) as usize / 100 + 1,
    );
    for p in positions {
        grid.set(((p - origin) / 100).to_point(), '*');
    }

    println!("{grid}");

    todo!();
}
