use num::ToPrimitive;

#[allow(unused)]
use crate::prelude::*;

fn distances_from(v: usize, edges: &HashMap<usize, Vec<usize>>) -> HashMap<usize, u64> {
    min_distances(v, |a| edges[a].iter().map(|b| (*b, 1)))
}

#[allow(unused)]
struct Grid {
    edges: HashMap<usize, Vec<usize>>,
    from_corner_a: HashMap<usize, u64>,
    from_corner_b: HashMap<usize, u64>,
    from_corner_c: HashMap<usize, u64>,
    from_corner_d: HashMap<usize, u64>,
    ac_edge_verts: Vec<(usize, u64)>,
    ad_edge_verts: Vec<(usize, u64)>,
    side_length: u64,
}

impl Grid {
    fn new(input: &str) -> Grid {
        fn parse_pairs(line: &str) -> impl Iterator<Item = (usize, usize)> {
            let (first, rest) = line.split_once("-").unwrap();
            let first = first.parse().unwrap();
            rest.split(',').map(move |second| {
                let second = second.parse().unwrap();
                (first, second)
            })
        }

        let mut edges = HashMap::<usize, Vec<usize>>::new();
        for (a, b) in input.lines().flat_map(parse_pairs) {
            let a_edges = edges.entry(a).or_default();
            if !a_edges.contains(&b) {
                a_edges.push(b);
            }

            let b_edges = edges.entry(b).or_default();
            if !b_edges.contains(&a) {
                b_edges.push(a);
            }
        }

        // We pick a random vertex and ask for min distances. The furthest will be a corner
        // because they are all taxicab distances.
        let corner_a = *distances_from(*edges.keys().next().unwrap(), &edges)
            .iter()
            .max_by_key(|(_v, dist)| *dist)
            .unwrap()
            .0;

        // Find distances from this corner to find opposite corner
        let from_corner_a = distances_from(corner_a, &edges);
        let (&corner_b, max_distance) =
            from_corner_a.iter().max_by_key(|(_v, dist)| *dist).unwrap();
        let from_corner_b = distances_from(corner_b, &edges);

        let side_length = max_distance / 2; // because of manhattan distance

        // Center line (diagonally separating corner_a and corner_b) is max_distance / 2 (ie side_length) from both corners
        let diag_verts = from_corner_a
            .iter()
            .filter_map(|(v, dist)| (*dist == side_length).then_some(*v))
            .collect_vec();

        // We can distinguish the remaining 2 corners in that set by having 2 neighbors (everything else will have 4).
        let candidate_corners = diag_verts
            .iter()
            .copied()
            .filter(|v| edges[v].len() == 2)
            .collect_vec();

        let (corner_c, corner_d) = candidate_corners.into_iter().collect_tuple().unwrap();
        let from_corner_c = distances_from(corner_c, &edges);
        let from_corner_d = distances_from(corner_d, &edges);

        // Grab all points along the edges from corner A to C/D
        // All edge pieces have a distance from the two adjacent corners which some to side_length
        let ac_edge_verts = from_corner_a
            .iter()
            .filter(|&(vert, dist)| dist + from_corner_c[vert] == side_length)
            .map(|(v, d)| (*v, *d))
            .collect_vec();

        let ad_edge_verts = from_corner_a
            .iter()
            .filter(|&(vert, dist)| dist + from_corner_d[vert] == side_length)
            .map(|(v, d)| (*v, *d))
            .collect_vec();

        Grid {
            edges,
            from_corner_a,
            from_corner_b,
            from_corner_c,
            from_corner_d,
            ac_edge_verts,
            ad_edge_verts,
            side_length,
        }
    }

    fn get_a_offset(&self, vert: usize) -> Vector2D<u64> {
        let distances = distances_from(vert, &self.edges);
        let ac_offset = self
            .ac_edge_verts
            .iter()
            .min_by_key(|(vert, _dist)| distances[vert])
            .map(|(_vert, dist)| dist)
            .unwrap();

        let ad_offset = self
            .ad_edge_verts
            .iter()
            .min_by_key(|(vert, _dist)| distances[vert])
            .map(|(_vert, dist)| dist)
            .unwrap();

        vec2(*ac_offset, *ad_offset)
    }
}

pub fn part1(input: &str, _is_sample: bool) -> usize {
    let grid = Grid::new(input);
    // Center is side_length distance from corner_a and corner_c (or corner_d, just not corner_b which is diagonally opposite corner_a)
    *grid
        .from_corner_a
        .iter()
        .filter(|(vert, dist)| {
            **dist == grid.side_length && grid.from_corner_c[&vert] == grid.side_length
        })
        .singleton()
        .unwrap()
        .0
}

pub fn part2(input: &str, _is_sample: bool) -> String {
    let grid = Grid::new(input);

    // Part 2: find coordinates of 2026 given:
    // The light with ID 1 goes at coordinates 47,30.
    // The light with ID 2 goes at coordinates 29,59.
    // The light with ID 3 goes at coordinates 56,35.

    // There are 8 possible layouts, given adjacent corners A, C and D
    // Which we can represent by the unit vectors pointing A -> C and A -> D
    // (B is the corner diagonally across from A)
    // A -> C | A -> D
    // --------------
    // (0, 1)   (1, 0)
    // (0, 1)   (-1, 0)
    // (0, -1)  (1, 0)
    // (0, -1)  (-1, 0)
    // (1, 0)   (0, 1)
    // (1, 0)   (0, -1)
    // (-1, 0)  (0, 1)
    // (-1, 0)  (0, -1)
    // Call these AC and AD (unit vectors)

    // We find all points along the A->C and A->D edge, and then
    // the closest of those to the ID 1/2/3 points (ie the edge point below/beside them) gives us the length
    // to multiply the AC/AD vector to get the coordinates.
    // This will produce a candidate set of positions for A, C and D.
    // We then try with the other 2 given points; if the candidate set of
    // positions for A, C and D are the same, then we have chosen the right orientation.

    let unit_vectors =
        cardinal_headings().flat_map(|ac| [(ac, ac.yx()), (ac, ac.yx() * -1)].into_iter());

    let known_verts = &[
        (1, point2(47, 30)),
        (2, point2(29, 59)),
        (3, point2(56, 35)),
    ];

    // Offset in AC, AD units.
    // Find closest edge vert and use its distance from A.
    // NB the "offsets" have an x coordinate of "number of steps from A towards C" and y is "... towards D".
    // These map to actually x/y coordinates depending on the orientation
    let known_verts_offset =
        known_verts.map(|(vert, point)| (vert, point, grid.get_a_offset(vert)));

    let (ac, ad, a_pos) = unit_vectors
        .filter_map(|(ac, ad)| {
            // Does this AC/AD pair give a consistent position?
            let implied_a_positions = known_verts_offset
                .iter()
                .map(|(_vert, point, offset)| {
                    *point - ac * offset.x.to_isize().unwrap() - ad * offset.y.to_isize().unwrap()
                })
                .unique();
            // Do we have a single unique position across all 3 points?
            implied_a_positions
                .singleton()
                .map(|a_pos| (ac, ad, a_pos))
                .ok()
        })
        .singleton() // Grab the one working orientation
        .unwrap();

    // Finally, given AC and AD, find position of 2026
    let target_offset = grid.get_a_offset(2026);
    let target_pos =
        a_pos + ac * target_offset.x.to_isize().unwrap() + ad * target_offset.y.to_isize().unwrap();
    format!("{target_pos:?}")
}
