use crate::*;

pub fn run() {
    assert_eq!(part1("assets/day10_test.txt"), 48384);
    dbg!(part1("assets/day10.txt"));
    assert_eq!(part2("assets/day10_test.txt"), 21 * 16 * 34);
    dbg!(part2("assets/day10.txt"));
}

fn part2(file: &str) -> usize {
    let regions = parse_file(file);
    regions
        .iter()
        .map(|region| region.steps_to_shelters2())
        .product()
}

fn part1(file: &str) -> usize {
    let regions = parse_file(file);
    regions
        .iter()
        .map(|region| region.steps_to_shelters1())
        .product()
}

impl Region {
    fn steps_to_shelters2(&self) -> usize {
        dijkstra(
            &self.robots,
            |r| self.valid_moves2(r).into_iter().map(move |m| (m, 1)),
            |r| self.at_shelters(r),
        )
        .unwrap()
        .1
    }

    fn at_shelters(&self, robots: &[Vec2<usize>]) -> bool {
        robots
            .iter()
            .all(|r| matches!(self.map[r.x][r.y], Tile::Shelter))
    }

    fn valid_moves2(&self, robots: &[Vec2<usize>]) -> Vec<Vec<Vec2<usize>>> {
        (0..4)
            .map(|i| {
                robots
                    .iter()
                    .map(|r| {
                        let test = adj_tiles(*r)[i];
                        if matches!(self.map[test.x][test.y], Tile::Crystal) {
                            *r
                        } else {
                            test
                        }
                    })
                    .collect()
            })
            .collect()
    }

    fn steps_to_shelters1(&self) -> usize {
        self.robots
            .iter()
            .map(|robot| {
                dijkstra(
                    robot,
                    |r| self.valid_moves1(*r).map(move |m| (m, 1)),
                    |r| self.at_shelter(*r),
                )
                .unwrap()
                .1
            })
            .sum()
    }

    fn at_shelter(&self, robot: Vec2<usize>) -> bool {
        matches!(self.map[robot.x][robot.y], Tile::Shelter)
    }

    fn valid_moves1(&self, robot: Vec2<usize>) -> impl Iterator<Item = Vec2<usize>> {
        adj_tiles(robot)
            .into_iter()
            .filter(|t| matches!(self.map[t.x][t.y], Tile::Path | Tile::Shelter))
    }
}

fn adj_tiles(p: Vec2<usize>) -> [Vec2<usize>; 4] {
    [
        Vec2::new(p.x + 1, p.y),
        Vec2::new(p.x - 1, p.y),
        Vec2::new(p.x, p.y + 1),
        Vec2::new(p.x, p.y - 1),
    ]
}

fn parse_file(file: &str) -> Vec<Region> {
    let file = read_file(file);
    let mut regions = Vec::new();
    let mut map = Vec::new();
    let mut robots = Vec::new();
    let mut ref_row = 0;
    file.lines().enumerate().for_each(|(i, line)| {
        if line.is_empty() {
            let map = std::mem::take(&mut map);
            let robots = std::mem::take(&mut robots);
            regions.push(Region { map, robots });
            ref_row = i + 1;
        } else {
            let mut row = Vec::new();
            line.chars().enumerate().for_each(|(j, tile)| {
                let tile = match tile {
                    '#' => Tile::Crystal,
                    '.' => Tile::Path,
                    'S' => Tile::Shelter,
                    '@' => {
                        robots.push(Vec2::new(i - ref_row, j));
                        Tile::Path
                    }
                    _ => unreachable!(),
                };
                row.push(tile);
            });
            map.push(row);
        }
    });
    regions.push(Region { map, robots });
    regions
}

#[derive(Clone)]
struct Region {
    map: Vec<Vec<Tile>>,
    robots: Vec<Vec2<usize>>,
}

#[derive(Copy, Clone)]
enum Tile {
    Crystal,
    Shelter,
    Path,
}
