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

fn search(grid: &Grid<char>, to_assign: &[Location]) -> Option<Grid<char>> {
    let Some(next) = to_assign.iter().find_map(|l| {
        let cell = grid.cell(*l);
        cell.and_then(|c| (*c.contents() == '.').then_some(c))
    }) else {
        // do we have a single loop?
        if flood_fill(grid.cell(to_assign[0]).unwrap(), |c| {
            connections(*c.contents())
                .iter()
                .flat_map(|hs| hs.into_iter().flat_map(move |h| c.offset(*h)))
                .collect_vec()
                .into_iter()
        })
        .len()
            == grid.cells().filter(|c| *c.contents() != '#').count()
        {
            return Some(grid.clone());
        } else {
            return None;
        }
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
        let mut mutated: Vec<Location> = vec![next.location()];
        while !mutated.is_empty() {
            let to_visit: HashSet<Location> = mutated
                .into_iter()
                .flat_map(|l| cardinal_neighbors(l))
                .collect();
            mutated = infer_step(&mut possible_grid, to_visit.into_iter());
        }

        if let Some(grid) = search(&possible_grid, to_assign) {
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
        info!("{grid}");
        let to_visit: HashSet<Location> = mutated.into_iter().flat_map(|l| neighbors(l)).collect();
        mutated = infer_step(&mut grid, to_visit.into_iter());
    }

    grid = search(
        &grid,
        &grid
            .cells()
            .filter_map(|c| (*c.contents() == '.').then_some(c.location()))
            .collect_vec()[..],
    )
    .unwrap();

    info!("finally {grid}");
    board_cost(&grid)
}
