use std::mem::forget;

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

fn connections(c: char) -> Option<[Heading; 2]> {
    CONNECTIONS
        .iter()
        .find_map(|(con, h, _)| (*con == c).then_some(*h))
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

pub fn board_cost(grid: &Grid<char>) -> usize {
    grid.cells()
        .map(|c| cost(*c.contents()) * (1 + c.location().x * 1000 + c.location().y) as usize)
        .sum()
}

fn get_reqs(cell: Cell<'_, char>) -> (Vec<Heading>, Vec<Heading>) {
    let reqs: Vec<(euclid::Vector2D<isize, euclid::UnknownUnit>, Option<bool>)> =
        cardinal_headings()
            .map(|h| (h, must_connect_to(cell, h)))
            .collect_vec();

    let obligatory = reqs
        .iter()
        .filter_map(|(h, req)| (*req == Some(true)).then_some(*h))
        .collect_vec();

    let optional = reqs
        .iter()
        .filter_map(|(h, req)| (*req == None).then_some(*h))
        .collect_vec();

    (obligatory, optional)
}

fn infer_step(grid: &mut Grid<char>, to_visit: impl Iterator<Item = Location>) -> Vec<Location> {
    let mut mutated = Vec::new();
    for location in to_visit {
        let Some(cell) = grid.cell(location) else {
            continue;
        };
        if *cell.contents() == '.' {
            let (obligatory, optional) = get_reqs(cell);

            let Some((a, b)) = (match (&obligatory[..], &optional[..]) {
                (&[], &[a, b]) => Some((a, b)),
                (&[a], &[b]) => Some((a, b)),
                (&[a, b], _) => Some((a, b)),
                _ => None,
            }) else {
                continue;
            };

            let c = connection_for([a, b]);
            grid.set(location, c);
            mutated.push(location);
        }
    }
    mutated
}

pub fn part1(input: &str, _is_sample: bool) -> usize {
    let mut grid = Grid::new_with_lines(input.lines());
    let all_locations = grid.locations().collect_vec();
    let mut mutated: Vec<Location> = infer_step(&mut grid, all_locations.into_iter());
    while !mutated.is_empty() {
        info!("{grid}");
        let to_visit: HashSet<Location> = mutated
            .into_iter()
            .flat_map(|l| cardinal_neighbors(l))
            .collect();
        mutated = infer_step(&mut grid, to_visit.into_iter());
    }

    info!("finally {grid}");
    board_cost(&grid)
}

fn search(grid: &Grid<char>, to_assign: &[Location], target_length: usize) -> Option<Grid<char>> {
    let Some(next) = to_assign.iter().find_map(|l| {
        let cell = grid.cell(*l);
        cell.and_then(|c| (*c.contents() == '.').then_some(c))
    }) else {
        return Some(grid.clone());
    };

    let (obligatory, optional) = get_reqs(next);
    let options = match (&obligatory[..], &optional[..]) {
        (&[a], _) if optional.len() > 0 => optional
            .iter()
            .map(|opt| connection_for([a, *opt]))
            .collect_vec(),
        (_, _) if optional.len() > 1 => optional
            .iter()
            .combinations(2)
            .map(|dirs| connection_for([*dirs[0], *dirs[1]]))
            .collect_vec(),
        _ => return None,
    };

    for option in options {
        let mut possible_grid = grid.clone();
        possible_grid.set(next.location(), option);
        info!(
            "set {:?} to {}, got {possible_grid}",
            next.location(),
            option
        );
        let mut mutated: Vec<Location> = vec![next.location()];
        while !mutated.is_empty() {
            let to_visit: HashSet<Location> = mutated
                .into_iter()
                .flat_map(|l| cardinal_neighbors(l))
                .collect();
            mutated = infer_step(&mut possible_grid, to_visit.into_iter());
        }

        info!("after inference, got {possible_grid} for {to_assign:?}");

        if let Some(c) = find_cycle(
            to_assign.iter().filter_map(|loc| {
                let cell = possible_grid.cell(*loc).unwrap();
                connections(*cell.contents()).map(|conns| (cell, -conns[0]))
            }),
            |&(cell, arrival)| {
                let directions = connections(*cell.contents()).unwrap();
                directions.into_iter().filter_map(move |d| {
                    let target = cell.offset(d).unwrap();
                    (d != -arrival && *target.contents() != '.').then_some((target, d))
                })
            },
        ) {
            if c.len() == target_length {
                info!("Completed {possible_grid}");
                return Some(possible_grid);
            } else {
                info!("Found short cycle in {possible_grid}");
                continue;
            }
        } else {
            info!("no cycles");
        }

        if let Some(grid) = search(&possible_grid, to_assign, target_length) {
            return Some(grid);
        }
    }
    None
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    let mut grid = Grid::new_with_lines(input.lines());
    let all_locations = grid.locations().collect_vec();
    let mut mutated: Vec<Location> = infer_step(&mut grid, all_locations.into_iter());
    while !mutated.is_empty() {
        let to_visit: HashSet<Location> = mutated.into_iter().flat_map(|l| neighbors(l)).collect();
        mutated = infer_step(&mut grid, to_visit.into_iter());
    }
    let target_length = grid.cells().filter(|c| *c.contents() != '#').count();

    info!("before search: {grid} target length {target_length}");

    // We used to divide into components here but there are cross-component dependencies.
    // Next idea: build a high level component-graph, search that for a loop, then locally
    // try to build that connectivity.

    grid = search(
        &grid,
        &grid
            .cells()
            .filter_map(|c| (*c.contents() == '.').then_some(c.location()))
            .collect_vec(),
        target_length,
    )
    .unwrap();

    info!("finally {grid}");
    board_cost(&grid)
}
