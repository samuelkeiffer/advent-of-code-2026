use crate::*;

pub fn run() {
    assert_eq!(part1("assets/day01_test.txt"), 186276);
    dbg!(part1("assets/day01.txt"));
    assert_eq!(part2("assets/day01_test.txt"), 193050);
    dbg!(part2("assets/day01.txt"));
}

fn part2(file: &str) -> i64 {
    let map = parse_file(file);
    map.into_iter()
        .sorted_by_key(|(_, count)| *count)
        .take(3)
        .map(|(id, _)| id)
        .product()
}

fn part1(file: &str) -> i64 {
    let map = parse_file(file);
    map.into_iter()
        .sorted_by_key(|(_, count)| -count)
        .take(3)
        .map(|(id, _)| id)
        .product()
}

fn parse_file(file: &str) -> HashMap<i64, i64> {
    let file = read_file(file);
    let mut map = HashMap::new();
    for id in file.lines().filter_map(|line| line.parse().ok()) {
        let count = map.entry(id).or_insert(0);
        *count += 1;
    }
    map
}
