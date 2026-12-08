use std::cell::RefCell;

use chumsky::{
    prelude::*,
    text::{ascii::ident, digits, whitespace},
};
use z3::ast::{Ast, Int};

#[allow(unused)]
use crate::prelude::*;

type Error<'a> = chumsky::extra::Err<Rich<'a, char, SimpleSpan>>;

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
enum LocationConstraint<'a> {
    Absolute(Point2D<i32>),
    Relative(&'a str, Vector2D<i32>),
    Between([&'a str; 2]),
}

use LocationConstraint::*;

fn number<'a>() -> impl Parser<'a, &'a str, i32, Error<'a>> {
    choice((one_of("-+").ignored(), empty()))
        .then(digits(10))
        .to_slice()
        .map(|s: &str| s.parse().unwrap())
}

fn coords<'a>() -> impl Parser<'a, &'a str, Vector2D<i32>, Error<'a>> {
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
            .map(|((name, first), second)| (name, Between([first, second]))),
    ))
    .separated_by(whitespace())
    .collect()
}

struct Constraints<'a> {
    solver: z3::Solver,
    locations: HashMap<&'a str, (Int, Int)>,
}

impl<'a> Constraints<'a> {
    fn new(input: &'a str) -> Self {
        let location_constraints = parser().parse(input).unwrap();

        let solver = z3::Solver::new();
        let locations = HashMap::new();

        let mut s = Self { solver, locations };

        for (name, constraint) in location_constraints {
            let (x, y) = s.get(name);

            match constraint {
                Absolute(p) => {
                    s.solver.assert(Int::eq(&x, p.x));
                    s.solver.assert(Int::eq(&y, p.y));
                }
                Relative(to, offset) => {
                    let (to_x, to_y) = s.get(to);
                    s.solver.assert(Int::eq(&x, to_x + offset.x));
                    s.solver.assert(Int::eq(&y, to_y + offset.y));
                }
                Between([a, b]) => {
                    let (a_x, a_y) = s.get(a);
                    let (b_x, b_y) = s.get(b);
                    let (dist_x, dist_y) =
                        (Int::fresh_const("between_x"), Int::fresh_const("between_y"));
                    s.solver.assert(Int::eq(&x, a_x + &dist_x));
                    s.solver.assert(Int::eq(&x, b_x - dist_x));
                    s.solver.assert(Int::eq(&y, a_y + &dist_y));
                    s.solver.assert(Int::eq(&y, b_y - dist_y));
                }
            }
        }

        // println!("{:?}", s.solver.get_assertions());
        assert!(s.solver.check() == z3::SatResult::Sat);

        s
    }

    fn get(&mut self, name: &'a str) -> (Int, Int) {
        let (x, y) = self.locations.entry(name).or_insert_with(|| {
            (
                z3::ast::Int::fresh_const(name),
                z3::ast::Int::fresh_const(name),
            )
        });
        (x.clone(), y.clone())
    }

    fn find(&mut self, name: &'a str) -> Vector2D<i64> {
        let model = self.solver.get_model().unwrap();
        let (x, y) = self.get(name);
        vec2(
            model.eval(&x, false).unwrap().as_i64().unwrap(),
            model.eval(&y, false).unwrap().as_i64().unwrap(),
        )
    }
}

pub fn part1(input: &str, _is_sample: bool) -> String {
    let mut constraints: Constraints<'_> = Constraints::new(input);
    format!("{:?}", constraints.find("SHOVEL"))
}

pub fn part2(input: &str, _is_sample: bool) -> String {
    let mut constraints: Constraints<'_> = Constraints::new(input);
    format!("{:?}", constraints.find("X"))
}
