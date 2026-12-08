use std::cell::RefCell;

use chumsky::{
    prelude::*,
    text::{ascii::ident, digits, whitespace},
};

#[allow(unused)]
use crate::prelude::*;

type Error<'a> = chumsky::extra::Err<Rich<'a, char, SimpleSpan>>;

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
enum LocationConstraint<'a> {
    Absolute(Point2D<isize>),
    Relative(&'a str, Vector2D<isize>),
    Between {
        midpoint: &'a str,
        endpoints: [&'a str; 2],
    },
}

use LocationConstraint::*;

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

fn parser<'a>() -> impl Parser<'a, &'a str, Vec<(&'a str, LocationConstraint<'a>)>, Error<'a>> {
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
            .map(|((name, first), second)| {
                (
                    name,
                    Between {
                        midpoint: name,
                        endpoints: [first, second],
                    },
                )
            }),
    ))
    .separated_by(whitespace())
    .collect()
}

struct SearchStack<'a> {
    stack: RefCell<Vec<&'a str>>,
}

struct SearchEntry<'a, 'b> {
    stack: &'b SearchStack<'a>,
}

impl<'a, 'b> Drop for SearchEntry<'a, 'b> {
    fn drop(&mut self) {
        self.stack.stack.borrow_mut().pop();
    }
}

impl<'a> SearchStack<'a> {
    pub fn new() -> Self {
        Self {
            stack: Vec::new().into(),
        }
    }
    #[must_use]
    pub fn push<'b>(&'b self, entry: &'a str) -> SearchEntry<'a, 'b> {
        self.stack.borrow_mut().push(entry);
        SearchEntry { stack: self }
    }

    pub fn contains(&self, entry: &'a str) -> bool {
        self.stack.borrow().contains(&entry)
    }
}

struct Constraints<'a> {
    location_constraints: HashMap<&'a str, HashSet<LocationConstraint<'a>>>,
    resolved: RefCell<HashMap<&'a str, Point2D<isize>>>,
}

impl<'a> Constraints<'a> {
    pub fn find(&self, target: &'a str, stack: &SearchStack<'a>) -> Option<Point2D<isize>> {
        if let Some(resolved) = self.resolved.borrow().get(target) {
            Some(*resolved)
        } else {
            if stack.contains(target) {
                return None;
            }
            let _entry = stack.push(target);
            println!("Looking up {target}");

            let constraints = self.location_constraints.get(target)?;

            if let Some(result) = constraints
                .iter()
                .filter_map(|constraint| self.resolve(target, *constraint, stack))
                .next()
            {
                println!("{target} is at {result:?}");
                self.resolved.borrow_mut().insert(target, result);
                Some(result)
            } else {
                println!("cannot resolve {target}");
                None
            }
        }
    }

    fn resolve(
        &self,
        target: &'a str,
        constraint: LocationConstraint<'a>,
        stack: &SearchStack<'a>,
    ) -> Option<Point2D<isize>> {
        let result = match constraint {
            Absolute(p) => p,
            Relative(to, offset) => {
                let to_point = self.find(to, stack)?;
                to_point + offset
            }
            Between {
                midpoint,
                endpoints,
            } => {
                if target == midpoint {
                    let a = self.find(endpoints[0], stack)?;
                    let b = self.find(endpoints[1], stack)?;
                    b + ((a - b) / 2)
                } else if target == endpoints[0] {
                    let a = self.find(midpoint, stack)?;
                    let b = self.find(endpoints[1], stack)?;
                    b + ((b - a) / 2)
                } else {
                    assert!(target == endpoints[1]);
                    let a = self.find(midpoint, stack)?;
                    let b = self.find(endpoints[0], stack)?;
                    b + ((b - a) / 2)
                }
            }
        };
        Some(result)
    }

    fn new(input: &'a str) -> Self {
        let location_constraints = Self::build_full_constraints(parser().parse(input).unwrap());
        let resolved = HashMap::new().into();

        Self {
            location_constraints,
            resolved,
        }
    }

    fn build_full_constraints(
        location_constraints: Vec<(&'a str, LocationConstraint<'a>)>,
    ) -> HashMap<&'a str, HashSet<LocationConstraint<'a>>> {
        let mut result: HashMap<&str, HashSet<LocationConstraint<'a>>> = HashMap::new();
        for (target, constraint) in location_constraints {
            match constraint {
                Absolute(_) => {
                    result.entry(target).or_default().insert(constraint);
                }
                Relative(to, offset) => {
                    result
                        .entry(target)
                        .or_default()
                        .insert(Relative(to, offset));
                    result
                        .entry(to)
                        .or_default()
                        .insert(Relative(target, -offset));
                }
                Between {
                    midpoint,
                    endpoints,
                } => {
                    assert!(midpoint == target); // from parser this is all that's possible

                    result.entry(midpoint).or_default().insert(constraint);
                    result.entry(endpoints[0]).or_default().insert(constraint);
                    result.entry(endpoints[1]).or_default().insert(constraint);
                }
            }
        }
        result
    }
}

pub fn part1(input: &str, _is_sample: bool) -> String {
    let constraints: Constraints<'_> = Constraints::new(input);
    format!("{:?}", constraints.find("SHOVEL", &SearchStack::new()))
}

pub fn part2(input: &str, _is_sample: bool) -> String {
    let constraints: Constraints<'_> = Constraints::new(input);
    format!("{:?}", constraints.find("X", &SearchStack::new()))
}
