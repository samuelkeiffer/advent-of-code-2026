use crate::*;

pub fn run() {
    assert_eq!(part1("assets/day11_test.txt"), 3545);
    dbg!(part1("assets/day11.txt"));
    assert_eq!(part2("assets/day11_test.txt"), 40);
    dbg!(part2("assets/day11.txt"));
}

fn part2(file: &str) -> i64 {
    let instructions = parse_file(file);
    let mut ranges = BTreeSet::new();
    ranges.insert([2026; 2]);
    for instruction in instructions.iter().rev() {
        ranges = instruction.back(std::mem::take(&mut ranges));
        ranges = consolidate(ranges);
    }
    ranges
        .iter()
        .fold(0, |acc, [low, high]| acc + high + 1 - low)
}

fn consolidate(mut ranges: BTreeSet<[i64; 2]>) -> BTreeSet<[i64; 2]> {
    let mut new_ranges = BTreeSet::new();
    if let Some([mut low, mut high]) = ranges.pop_first() {
        for [low_b, high_b] in ranges.into_iter() {
            if low_b == high + 1 {
                high = high_b
            } else {
                new_ranges.insert([low, high]);
                [low, high] = [low_b, high_b];
            }
        }
        new_ranges.insert([low, high]);
    }
    new_ranges
}

fn part1(file: &str) -> i64 {
    let instructions = parse_file(file);
    let mut acc = 2026;
    for instruction in instructions {
        acc = instruction.run(acc);
    }
    acc
}

impl Instruction {
    fn back(&self, end_ranges: BTreeSet<[i64; 2]>) -> BTreeSet<[i64; 2]> {
        let mut start_ranges = BTreeSet::new();
        for [end_l, end_h] in end_ranges {
            let (start_l, start_h) = match self.kind {
                InstructionKind::Add(val) => (end_l - val, end_h - val),
                InstructionKind::Sub(val) => (val - end_h, val - end_l),
            };
            if let Some(cond) = self.cond {
                match cond {
                    Condition::Gt(tp) => {
                        if start_h > tp {
                            start_ranges.insert([start_l.max(tp + 1), start_h]);
                        }
                        if end_l <= tp {
                            start_ranges.insert([end_l, end_h.min(tp)]);
                        }
                    }
                    Condition::Lt(tp) => {
                        if start_l < tp {
                            start_ranges.insert([start_l, start_h.min(tp - 1)]);
                        }
                        if end_h >= tp {
                            start_ranges.insert([end_l.max(tp), end_h]);
                        }
                    }
                }
            } else {
                start_ranges.insert([start_l, start_h]);
            }
        }
        start_ranges
    }

    fn run(&self, acc: i64) -> i64 {
        if self.cond.is_none_or(|cond| match cond {
            Condition::Gt(tp) => acc > tp,
            Condition::Lt(tp) => acc < tp,
        }) {
            match self.kind {
                InstructionKind::Add(val) => val + acc,
                InstructionKind::Sub(val) => val - acc,
            }
        } else {
            acc
        }
    }
}

fn parse_file(file: &str) -> Vec<Instruction> {
    let file = read_file(file);
    let regex_add = Regex::new(r"acc = acc \+ (.*)").unwrap();
    let regex_sub = Regex::new(r"acc = (.*) - acc").unwrap();
    let regex_gt = Regex::new(r"acc > (.*)").unwrap();
    let regex_lt = Regex::new(r"acc < (.*)").unwrap();
    file.lines()
        .map(|line| {
            let (kind, cond) = if let Some((kind, cond)) = line.split_once(" if ") {
                (kind, Some(cond))
            } else {
                (line, None)
            };
            let kind = match (regex_add.captures(kind), regex_sub.captures(kind)) {
                (Some(add), None) => InstructionKind::Add(add[1].parse().unwrap()),
                (None, Some(sub)) => InstructionKind::Sub(sub[1].parse().unwrap()),
                _ => unreachable!(),
            };
            let cond = cond.map(
                |cond| match (regex_gt.captures(cond), regex_lt.captures(cond)) {
                    (Some(gt), None) => Condition::Gt(gt[1].parse().unwrap()),
                    (None, Some(lt)) => Condition::Lt(lt[1].parse().unwrap()),
                    _ => unreachable!(),
                },
            );
            Instruction { kind, cond }
        })
        .collect()
}

#[derive(Copy, Clone)]
struct Instruction {
    kind: InstructionKind,
    cond: Option<Condition>,
}

#[derive(Copy, Clone)]
enum Condition {
    Gt(i64),
    Lt(i64),
}

#[derive(Copy, Clone)]
enum InstructionKind {
    Add(i64),
    Sub(i64),
}
