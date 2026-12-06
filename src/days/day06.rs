use crate::*;

pub fn run() {
    assert_eq!(part1("assets/day06_test.txt"), 6);
    dbg!(part1("assets/day06.txt"));
    assert_eq!(
        part2(
            "assets/day06_test.txt",
            [Vec2::new(11, 20), Vec2::new(10, 22), Vec2::new(12, 20)],
            7
        ),
        Vec2::new(12, 22)
    );
    dbg!(part2(
        "assets/day06.txt",
        [Vec2::new(47, 30), Vec2::new(29, 59), Vec2::new(56, 35)],
        2026
    ));
}

fn part2(file: &str, coords: [Vec2<i64>; 3], check: u64) -> Vec2<i64> {
    loop {
        let connections = parse_file(file);
        let map = build_map(&connections);
        let coord_lookup = map
            .iter()
            .enumerate()
            .flat_map(|(i, row)| {
                row.iter()
                    .enumerate()
                    .map(move |(j, light)| (*light, Vec2::new(i as i64, j as i64)))
            })
            .collect::<HashMap<u64, Vec2<i64>>>();
        let offset_a = coord_lookup.get(&1).unwrap() - coords[0];
        let offset_b = coord_lookup.get(&2).unwrap() - coords[1];
        let offset_c = coord_lookup.get(&3).unwrap() - coords[2];
        if offset_a == offset_b && offset_a == offset_c {
            return *coord_lookup.get(&check).unwrap() - offset_a;
        }
    }
}

fn part1(file: &str) -> u64 {
    let connections = parse_file(file);
    let map = build_map(&connections);
    map[map.len() / 2][map.len() / 2]
}

fn build_map(connections: &HashMap<u64, HashSet<u64>>) -> Vec<Vec<u64>> {
    let mut placed = HashSet::new();
    let mut map = Vec::new();
    let corner = connections
        .iter()
        .find(|(_, rights)| rights.len() == 2)
        .map(|(left, _)| left)
        .unwrap();
    map.push(vec![*corner]);
    placed.insert(*corner);
    let mut last = *corner;

    while let Some(edge) = connections.get(&last).and_then(|lights| {
        lights.iter().find(|light| {
            !placed.contains(light)
                && connections
                    .get(light)
                    .is_some_and(|adj_lights| adj_lights.len() < 4)
        })
    }) {
        map[0].push(*edge);
        placed.insert(*edge);
        last = *edge;
        if connections
            .get(edge)
            .is_some_and(|lights| lights.len() == 2)
        {
            break;
        }
    }

    last = *corner;
    while let Some(row_start) = connections
        .get(&last)
        .and_then(|lights| lights.iter().find(|light| !placed.contains(light)))
    {
        map.push(vec![*row_start]);
        placed.insert(*row_start);
        last = *row_start;
        let mut last_b = *row_start;
        while let Some(next_light) = connections.get(&last_b).and_then(|lights| {
            lights.iter().find(|light| {
                !placed.contains(light)
                    && connections.get(light).is_some_and(|lights_b| {
                        lights_b
                            .iter()
                            .filter(|light_b| placed.contains(light_b))
                            .count()
                            == 2
                    })
            })
        }) {
            let index = map.len() - 1;
            map[index].push(*next_light);
            placed.insert(*next_light);
            last_b = *next_light;
        }
    }

    map
}

fn parse_file(file: &str) -> HashMap<u64, HashSet<u64>> {
    let file = read_file(file);
    let mut connections = HashMap::new();
    for instruction in file.lines() {
        if let Some((left, right_lights)) = instruction.split_once('-') {
            let left = left.parse().unwrap();
            for right in right_lights.split(',') {
                let right = right.parse().unwrap();
                connections
                    .entry(left)
                    .and_modify(|c: &mut HashSet<u64>| {
                        c.insert(right);
                    })
                    .or_insert({
                        let mut set = HashSet::new();
                        set.insert(right);
                        set
                    });
                connections
                    .entry(right)
                    .and_modify(|c| {
                        c.insert(left);
                    })
                    .or_insert({
                        let mut set = HashSet::new();
                        set.insert(left);
                        set
                    });
            }
        }
    }
    connections
}
