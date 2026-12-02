use crate::*;

pub fn run() {
    // assert_eq!(part1("assets/day02_test.txt"), 16);
    dbg!(part1("assets/day02.txt"));
    assert_eq!(part2("assets/day02_test.txt"), 32);
    dbg!(part2("assets/day02.txt"));
}

fn part2(file: &str) -> u64 {
    let path = parse_file(file);
    path.iter()
        .sorted()
        .rev()
        .map(|pos| (0, pos))
        .fold((0, Waypoint::Red), |(dist, start), (_, next)| {
            (dist + start.distance(*next), *next)
        })
        .0
}

fn part1(file: &str) -> u64 {
    let path = parse_file(file);
    path.iter()
        .map(|pos| (0, pos))
        .fold((0, Waypoint::Red), |(dist, start), (_, next)| {
            (dist + start.distance(*next), *next)
        })
        .0
}

fn parse_file(file: &str) -> Vec<Waypoint> {
    let file = read_file(file);
    file.chars().filter_map(Waypoint::from_char).collect()
}

impl Waypoint {
    fn distance(self, other: Self) -> u64 {
        if other as u64 > self as u64 {
            other as u64 - self as u64
        } else {
            (other as u64) + 6 - (self as u64)
        }
    }

    fn from_char(c: char) -> Option<Waypoint> {
        match c {
            'r' => Some(Self::Red),
            'o' => Some(Self::Orange),
            'y' => Some(Self::Yellow),
            'g' => Some(Self::Green),
            'b' => Some(Self::Blue),
            'v' => Some(Self::Violet),
            _ => None,
        }
    }
}

#[repr(u8)]
#[derive(Copy, Clone, Ord, Eq, PartialOrd, PartialEq)]
enum Waypoint {
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
    Red = 6,
}
