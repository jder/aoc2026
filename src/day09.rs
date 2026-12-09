use log::info;

#[allow(unused)]
use crate::prelude::*;

static CONNECTIONS: [(char, [Heading; 2], usize); 6] = [
    ('|', [NORTH, SOUTH], 2),
    ('-', [EAST, WEST], 3),
    ('F', [SOUTH, EAST], 5),
    ('7', [SOUTH, WEST], 7),
    ('L', [NORTH, EAST], 11),
    ('J', [NORTH, WEST], 13),
];

fn connections(c: char) -> Option<&'static [Heading; 2]> {
    CONNECTIONS
        .iter()
        .find_map(|(con, h, _)| (*con == c).then_some(h))
}

fn connection_for([a, b]: [Heading; 2]) -> char {
    CONNECTIONS
        .iter()
        .find(|(_, h, _)| h == &[a, b] || h == &[b, a])
        .unwrap()
        .0
}

fn cost(c: char) -> usize {
    CONNECTIONS
        .iter()
        .find_map(|(conn, _, cost)| (*conn == c).then_some(*cost))
        .unwrap_or(0)
}

fn must_connect_to(target: Cell<'_, char>, direction: Heading) -> Option<bool> {
    let Some(neighbor) = target.offset(direction) else {
        return Some(false);
    };
    if *neighbor.contents() == '#' {
        Some(false)
    } else {
        connections(*neighbor.contents())
            .map(|headings| headings.contains(&(target.location() - neighbor.location())))
    }
}

pub fn part1(input: &str, _is_sample: bool) -> usize {
    let mut grid = Grid::new_with_lines(input.lines());
    let mut mutated: Vec<Location> = grid.locations().collect();
    while !mutated.is_empty() {
        info!("{grid}");
        let to_visit: HashSet<Location> = mutated.drain(..).flat_map(|l| neighbors(l)).collect();
        for location in to_visit {
            let Some(cell) = grid.cell(location) else {
                continue;
            };
            if *cell.contents() == '.' {
                let reqs = cardinal_headings()
                    .map(|h| (h, must_connect_to(cell, h)))
                    .collect_vec();

                let obligatory = reqs
                    .iter()
                    .filter_map(|(h, req)| (*req == Some(true)).then_some(h))
                    .collect_vec();

                let optional = reqs
                    .iter()
                    .filter_map(|(h, req)| (*req == None).then_some(h))
                    .collect_vec();

                info!("at {cell:?}, got {obligatory:?} and {optional:?}");

                let Some((a, b)) = (match (&obligatory[..], &optional[..]) {
                    (&[], &[a, b]) => Some((a, b)),
                    (&[a], &[b]) => Some((a, b)),
                    (&[a, b], _) => Some((a, b)),
                    _ => None,
                }) else {
                    continue;
                };

                let c = connection_for([*a, *b]);
                grid.set(location, c);
                mutated.push(location);
            }
        }
    }

    info!("finally {grid}");

    grid.cells()
        .map(|c| cost(*c.contents()) * (1 + c.location().x * 1000 + c.location().y) as usize)
        .sum()
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    todo!()
}
