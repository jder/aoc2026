use chumsky::{
    prelude::*,
    text::{ascii::ident, digits, whitespace},
};
use log::info;
use z3::ast::Real;

#[allow(unused)]
use crate::prelude::*;

type Error<'a> = chumsky::extra::Err<Rich<'a, char, SimpleSpan>>;

#[derive(PartialEq, Eq, Hash, Clone, Copy, Debug)]
enum LocationConstraint<'a> {
    Absolute(Point2D<i64>),
    Relative(&'a str, Vector2D<i64>),
    Between([&'a str; 2]),
}

use LocationConstraint::*;

fn number<'a>() -> impl Parser<'a, &'a str, i64, Error<'a>> {
    choice((one_of("-+").ignored(), empty()))
        .then(digits(10))
        .to_slice()
        .map(|s: &str| s.parse().unwrap())
}

fn coords<'a>() -> impl Parser<'a, &'a str, Vector2D<i64>, Error<'a>> {
    number()
        .then_ignore(just(","))
        .then(number())
        .map(|(x, y)| vec2(x, y))
}

fn parser<'a>() -> impl Parser<'a, &'a str, HashMap<&'a str, Vec<LocationConstraint<'a>>>, Error<'a>>
{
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
    .collect::<Vec<(&'a str, LocationConstraint<'a>)>>()
    .map(|vec| {
        let mut result: HashMap<&'a str, Vec<LocationConstraint<'a>>> = HashMap::new();
        for (k, v) in vec {
            result.entry(k).or_default().push(v)
        }
        result
    })
}

struct Constraints<'a> {
    solver: z3::Solver,
    locations: HashMap<&'a str, (Real, Real)>,
    location_constraints: HashMap<&'a str, Vec<LocationConstraint<'a>>>,
    deps: HashMap<&'a str, HashSet<&'a str>>,
}

impl<'a> Constraints<'a> {
    fn new(input: &'a str) -> Self {
        let location_constraints = parser().parse(input).unwrap();

        let solver = z3::Solver::new();
        let locations = HashMap::new();

        let mut deps: HashMap<&str, HashSet<&'a str>> = HashMap::new();
        for (key, constraints) in location_constraints.iter() {
            for constraint in constraints {
                match constraint {
                    Absolute(_) => {}
                    Relative(to, _) => {
                        deps.entry(key).or_default().insert(to);
                        deps.entry(to).or_default().insert(key);
                    }
                    Between([a, b]) => {
                        deps.entry(key).or_default().insert(a);
                        deps.entry(key).or_default().insert(b);
                        deps.entry(a).or_default().insert(key);
                        deps.entry(a).or_default().insert(b);
                        deps.entry(b).or_default().insert(key);
                        deps.entry(b).or_default().insert(a);
                    }
                }
            }
        }

        Self {
            solver,
            locations,
            location_constraints,
            deps,
        }
    }

    fn get(&mut self, name: &'a str) -> (Real, Real) {
        let (x, y) = self.locations.entry(name).or_insert_with(|| {
            (
                z3::ast::Real::fresh_const(name),
                z3::ast::Real::fresh_const(name),
            )
        });
        (x.clone(), y.clone())
    }

    fn populate_needed(&self, name: &'a str, needed: &mut HashSet<&'a str>) {
        if !needed.contains(name) {
            needed.insert(name);
            for dep in self.deps.get(name).into_iter().flatten() {
                self.populate_needed(dep, needed);
            }
        }
    }

    fn find(&mut self, name: &'a str) -> Vector2D<i64> {
        let mut needed = HashSet::new();
        self.populate_needed(name, &mut needed);

        let mut bools = Vec::new();

        for name in needed {
            let (x, y) = self.get(name);
            let Some(constraints) = self.location_constraints.get(name) else {
                continue;
            };

            for constraint in constraints.clone() {
                match constraint {
                    Absolute(p) => {
                        bools.push(Real::eq(&x, Real::from_rational(p.x, 1)));
                        bools.push(Real::eq(&y, Real::from_rational(p.y, 1)));
                    }
                    Relative(to, offset) => {
                        let (to_x, to_y) = self.get(to);
                        bools.push(Real::eq(&x, to_x + Real::from_rational(offset.x, 1)));
                        bools.push(Real::eq(&y, to_y + Real::from_rational(offset.y, 1)));
                    }
                    Between([a, b]) => {
                        let (a_x, a_y) = self.get(a);
                        let (b_x, b_y) = self.get(b);
                        bools.push(Real::eq(&x, (a_x + b_x) / Real::from_rational(2, 1)));
                        bools.push(Real::eq(&y, (a_y + b_y) / Real::from_rational(2, 1)));
                    }
                }
            }
        }

        let result = self.solver.check_assumptions(&bools);
        info!("{:?}: {:?}", result, self.solver.get_unsat_core());

        let model = self.solver.get_model().unwrap();
        let (x, y) = self.get(name);
        vec2(
            model.eval(&x, false).unwrap().approx_f64() as i64,
            model.eval(&y, false).unwrap().approx_f64() as i64,
        )
    }
}

pub fn part1(input: &str, _is_sample: bool) -> String {
    let mut constraints: Constraints<'_> = Constraints::new(input);
    let result = constraints.find("SHOVEL");
    format!("{},{}", result.x, result.y)
}

pub fn part2(input: &str, _is_sample: bool) -> String {
    let mut constraints: Constraints<'_> = Constraints::new(input);
    let result = constraints.find("X");
    format!("{},{}", result.x, result.y)
}
