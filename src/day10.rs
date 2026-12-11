use log::info;

#[allow(unused)]
use crate::prelude::*;

pub fn part1(input: &str, _is_sample: bool) -> usize {
    input
        .split("\n\n")
        .map(|block| {
            let grid = Grid::new_with_lines(block.lines());
            let starts = grid.cells().filter(|c| *c.contents() == '@');
            let ends = grid.cells().filter(|c| *c.contents() == 'S').collect_vec();

            starts
                .map(|start| {
                    let dists = min_distances(start, |c| {
                        c.cardinal_neighbors()
                            .filter_map(|n| (*n.contents() != '#').then_some((n, 1)))
                    });
                    let target = ends
                        .iter()
                        .filter(|e| dists.contains_key(e))
                        .singleton()
                        .unwrap();
                    dists[target] as usize
                })
                .sum::<usize>()
        })
        .product()
}

fn all_dists(robots: &[Cell<'_, char>], dists: &[HashMap<Cell<'_, char>, u64>]) -> usize {
    robots
        .iter()
        .zip(dists.iter())
        .map(|(r, d)| d[r])
        .sum::<u64>() as usize
}

pub fn part2(input: &str, _is_sample: bool) -> usize {
    input
        .split("\n\n")
        .map(|block| {
            let grid = Grid::new_with_lines(block.lines());
            let starts = grid.cells().filter(|c| *c.contents() == '@').collect_vec();
            let ends = grid.cells().filter(|c| *c.contents() == 'S');

            let (robots, distances_per_robot): &(Vec<_>, Vec<_>) = &ends
                .map(|end| {
                    let dists = min_distances(end, |c| {
                        c.cardinal_neighbors()
                            .filter_map(|n| (*n.contents() != '#').then_some((n, 1)))
                    });
                    let robot = starts
                        .iter()
                        .filter(|e| dists.contains_key(e))
                        .singleton()
                        .unwrap();
                    (robot, dists)
                })
                .unzip();

            let best = min_distance_to(
                robots.clone(),
                |robots, _| all_dists(&robots, &distances_per_robot) == 0,
                |robots| {
                    let now = all_dists(&robots, &distances_per_robot);
                    info!("exploring from {robots:?} with score {now}");
                    let robots = robots.clone();
                    cardinal_headings().filter_map(move |heading| {
                        let new_robots = robots
                            .iter()
                            .map(|r| {
                                r.offset(heading)
                                    .filter(|c| *c.contents() != '#')
                                    .unwrap_or(*r)
                            })
                            .collect_vec();

                        (new_robots != robots).then_some((new_robots, 1))
                    })
                },
            )
            .unwrap() as usize;

            info!("best is {best} for {grid}");
            best
        })
        .product()
}
