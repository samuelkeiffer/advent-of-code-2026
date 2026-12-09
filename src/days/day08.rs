use crate::*;

pub fn run() {
    assert_eq!(part1("assets/day08_test.txt"), "dceacbed");
    dbg!(part1("assets/day08.txt"));
    assert_eq!(part2("assets/day08_test.txt"), "edebcaac");
    dbg!(part2("assets/day08.txt"));
}

fn part2(file: &str) -> String {
    let parameters = parse_file(file);
    let start = parameters.start + 100000000000000;
    let end = start + parameters.length;
    let mut step_offsets = HashMap::new();
    let mut step = 1;
    let mut index = parameters.seed.len() + 1;
    while index < end {
        step_offsets.insert(step, (index, index + step));
        index += step;
        step += 1;
    }
    (start..end)
        .map(|i| char_lookup(&parameters.seed, i, &step_offsets))
        .collect::<String>()
}

fn char_lookup(
    seed: &str,
    mut index: usize,
    step_offsets: &HashMap<usize, (usize, usize)>,
) -> char {
    while index > seed.len() {
        let (step, offset) = step_offsets
            .iter()
            .find_map(|(step, (start, end))| {
                if index >= *start && index < *end {
                    Some((step, (index - start + 1)))
                } else {
                    None
                }
            })
            .unwrap();
        index = step * 2 - offset;
    }
    seed.chars().nth(index - 1).unwrap()
}

fn part1(file: &str) -> String {
    let parameters = parse_file(file);
    let mut string = parameters.seed.clone();
    let mut len = string.len();
    let mut i = 1;
    while len < parameters.start + parameters.length {
        extend_seed(&mut string, i);
        i += 1;
        len = string.len();
    }
    string
        .chars()
        .skip(parameters.start - 1)
        .take(parameters.length)
        .collect::<String>()
}

fn extend_seed(string: &mut String, step: usize) {
    let append = string
        .chars()
        .skip(step - 1)
        .take(step)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<String>();
    *string = string.to_owned() + &append;
}

fn parse_file(file: &str) -> Parameters {
    let file = read_file(file);
    let mut seed = String::new();
    let mut start = 0;
    let mut length = 0;
    for line in file.lines() {
        if let Some(seed_b) = line.strip_prefix("Seed: ") {
            seed = seed_b.to_string();
        }
        if let Some(start_b) = line.strip_prefix("Password start: ") {
            start = start_b.parse().unwrap();
        }
        if let Some(length_b) = line.strip_prefix("Password length: ") {
            length = length_b.parse().unwrap();
        }
    }
    Parameters {
        seed,
        start,
        length,
    }
}

struct Parameters {
    seed: String,
    start: usize,
    length: usize,
}
