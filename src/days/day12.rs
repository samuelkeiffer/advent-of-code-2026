use crate::*;

pub fn run() {
    assert_eq!(part1("assets/day12_test.txt", 1), 40);
    assert_eq!(part1("assets/day12_test.txt", 9), 19472200);
    dbg!(part1("assets/day12.txt", 9));
}

fn part1(file: &str, recursions: usize) -> u64 {
    let schematics = parse_file(file);
    let mut path_costs = BTreeMap::new();
    for r in 0..=recursions {
        for (id, schematic) in &schematics {
            let costs = schematic.path_cost(r, &path_costs);
            path_costs.insert((r, *id), costs);
        }
    }
    path_costs
        .get(&(recursions, 'T'))
        .and_then(|pc| pc.left_right)
        .unwrap()
}

impl Schematic {
    fn path_cost(
        &self,
        recursions: usize,
        path_costs: &BTreeMap<(usize, char), PathCost>,
    ) -> PathCost {
        let last = self.mundane.len() - 1;
        let center = self.mundane.len() / 2;
        if recursions == 0 {
            let adj = |pos: Vec2<usize>| {
                (pos.x > 0)
                    .then(|| Vec2::new(pos.x - 1, pos.y))
                    .into_iter()
                    .chain((pos.x < last).then(|| Vec2::new(pos.x + 1, pos.y)))
                    .chain((pos.y > 0).then(|| Vec2::new(pos.x, pos.y - 1)))
                    .chain((pos.y < last).then(|| Vec2::new(pos.x, pos.y + 1)))
                    .filter(|pos| self.mundane[pos.x][pos.y])
            };
            let up_left = {
                dijkstra(
                    &Vec2::new(0, center),
                    |p| adj(*p).map(|p| (p, 1)),
                    |p| *p == Vec2::new(center, 0),
                )
                .map(|p| p.1)
            };
            let up_right = {
                dijkstra(
                    &Vec2::new(0, center),
                    |p| adj(*p).map(|p| (p, 1)),
                    |p| *p == Vec2::new(center, last),
                )
                .map(|p| p.1)
            };
            let up_down = {
                dijkstra(
                    &Vec2::new(0, center),
                    |p| adj(*p).map(|p| (p, 1)),
                    |p| *p == Vec2::new(last, center),
                )
                .map(|p| p.1)
            };
            let down_left = {
                dijkstra(
                    &Vec2::new(last, center),
                    |p| adj(*p).map(|p| (p, 1)),
                    |p| *p == Vec2::new(center, 0),
                )
                .map(|p| p.1)
            };
            let down_right = {
                dijkstra(
                    &Vec2::new(last, center),
                    |p| adj(*p).map(|p| (p, 1)),
                    |p| *p == Vec2::new(center, last),
                )
                .map(|p| p.1)
            };
            let left_right = {
                dijkstra(
                    &Vec2::new(center, 0),
                    |p| adj(*p).map(|p| (p, 1)),
                    |p| *p == Vec2::new(center, last),
                )
                .map(|p| p.1)
            };
            PathCost {
                up_left,
                up_right,
                up_down,
                down_left,
                down_right,
                left_right,
            }
        } else {
            let adj_costs = |(pos, dir): (Vec2<usize>, Dir)| {
                match dir {
                    Dir::Up => (pos.x > 0).then(|| (Vec2::new(pos.x - 1, pos.y), Dir::Down)),
                    Dir::Down => (pos.x < last).then(|| (Vec2::new(pos.x + 1, pos.y), Dir::Up)),
                    Dir::Left => (pos.y > 0).then(|| (Vec2::new(pos.x, pos.y - 1), Dir::Right)),
                    Dir::Right => (pos.y < last).then(|| (Vec2::new(pos.x, pos.y + 1), Dir::Left)),
                }
                .map(|p| (p, 1))
                .into_iter()
                .chain(
                    path_costs
                        .get(&(recursions - 1, self.recursive[pos.x][pos.y]))
                        .unwrap()
                        .paths(dir)
                        .map(move |(dir, cost)| ((pos, dir), cost)),
                )
            };
            let up_left = dijkstra(
                &(Vec2::new(0, center), Dir::Up),
                |p| adj_costs(*p),
                |p| *p == (Vec2::new(center, 0), Dir::Left),
            )
            .map(|p| p.1);
            let up_right = dijkstra(
                &(Vec2::new(0, center), Dir::Up),
                |p| adj_costs(*p),
                |p| *p == (Vec2::new(center, last), Dir::Right),
            )
            .map(|p| p.1);
            let up_down = dijkstra(
                &(Vec2::new(0, center), Dir::Up),
                |p| adj_costs(*p),
                |p| *p == (Vec2::new(last, center), Dir::Down),
            )
            .map(|p| p.1);
            let down_left = dijkstra(
                &(Vec2::new(last, center), Dir::Down),
                |p| adj_costs(*p),
                |p| *p == (Vec2::new(center, 0), Dir::Left),
            )
            .map(|p| p.1);
            let down_right = dijkstra(
                &(Vec2::new(last, center), Dir::Down),
                |p| adj_costs(*p),
                |p| *p == (Vec2::new(center, last), Dir::Right),
            )
            .map(|p| p.1);
            let left_right = dijkstra(
                &(Vec2::new(center, 0), Dir::Left),
                |p| adj_costs(*p),
                |p| *p == (Vec2::new(center, last), Dir::Right),
            )
            .map(|p| p.1);
            PathCost {
                up_left,
                up_right,
                up_down,
                down_left,
                down_right,
                left_right,
            }
        }
    }
}

impl PathCost {
    fn paths(&self, dir: Dir) -> impl Iterator<Item = (Dir, u64)> {
        match dir {
            Dir::Up => [
                (Dir::Left, self.up_left),
                (Dir::Right, self.up_right),
                (Dir::Down, self.up_down),
            ],
            Dir::Down => [
                (Dir::Left, self.down_left),
                (Dir::Right, self.down_right),
                (Dir::Up, self.up_down),
            ],
            Dir::Left => [
                (Dir::Up, self.up_left),
                (Dir::Down, self.down_left),
                (Dir::Right, self.left_right),
            ],
            Dir::Right => [
                (Dir::Up, self.up_right),
                (Dir::Down, self.down_right),
                (Dir::Left, self.left_right),
            ],
        }
        .into_iter()
        .filter_map(|(dir, cost)| cost.map(|c| (dir, c)))
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Hash, Eq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Copy, Clone, Debug)]
struct PathCost {
    up_left: Option<u64>,
    up_right: Option<u64>,
    up_down: Option<u64>,
    down_left: Option<u64>,
    down_right: Option<u64>,
    left_right: Option<u64>,
}

fn parse_file(file: &str) -> HashMap<char, Schematic> {
    let file = read_file(file);
    let mut schematics = HashMap::new();
    let mut room = ' ';
    let mut mundane = Vec::new();
    let mut recursive = Vec::new();
    let mut read_mundane = false;
    let room_regex = Regex::new("Room \"(.)\":").unwrap();
    for line in file.lines() {
        if let Some(room_id) = room_regex.captures(line) {
            if read_mundane {
                let mundane = std::mem::take(&mut mundane);
                let recursive = std::mem::take(&mut recursive);
                schematics.insert(room, Schematic { mundane, recursive });
            }
            room = room_id[1].chars().next().unwrap();
            read_mundane = true;
        } else if line.is_empty() {
            read_mundane = !read_mundane;
        } else {
            if read_mundane {
                mundane.push(line.chars().map(|c| matches!(c, '.')).collect());
            } else {
                recursive.push(line.chars().collect());
            }
        }
    }
    schematics.insert(room, Schematic { mundane, recursive });
    schematics
}

struct Schematic {
    mundane: Vec<Vec<bool>>,
    recursive: Vec<Vec<char>>,
}
