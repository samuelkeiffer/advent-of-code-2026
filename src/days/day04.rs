use crate::*;

pub fn run() {
    // assert_eq!(part1("assets/day04_test.txt"), 16);
    dbg!(part1("assets/day04.txt"));
    assert_eq!(part2("assets/day04_test.txt"), 16);
    dbg!(part2("assets/day04.txt"));
}

fn part2(file: &str) -> usize {
    let barcode = parse_file(file)
        .into_iter()
        .flatten()
        .collect::<Vec<Option<Color>>>()
        .clone();
    let mut instructions = Vec::new();
    for color in &barcode {
        instructions.push(*color);
        if instructions_valid(&barcode, instructions.clone()) {
            break;
        }
    }
    instructions.len()
}

fn part1(file: &str) -> usize {
    let barcodes = parse_file(file);
    let mut instruction_count = 0;
    for barcode in barcodes {
        let mut instructions = Vec::new();
        for color in &barcode {
            instructions.push(*color);
            if instructions_valid(&barcode, instructions.clone()) {
                break;
            }
        }
        instruction_count += instructions.len();
    }
    instruction_count
}

fn parse_file(file: &str) -> Vec<Vec<Option<Color>>> {
    let file = read_file(file);
    file.lines()
        .map(|l| l.chars().map(Color::from_char).collect())
        .collect()
}

fn instructions_valid(barcode: &[Option<Color>], mut instructions: Vec<Option<Color>>) -> bool {
    barcode.iter().enumerate().all(|(i, c)| {
        let index = i % instructions.len();
        let instr = instructions[index];
        match (c, instr) {
            (Some(c), Some(instr)) => *c == instr,
            (Some(c), None) => {
                instructions[index] = Some(*c);
                true
            }
            (None, _) => true,
        }
    })
}

impl Color {
    fn from_char(c: char) -> Option<Self> {
        match c {
            'r' => Some(Self::Red),
            'o' => Some(Self::Orange),
            'y' => Some(Self::Yellow),
            'g' => Some(Self::Green),
            'b' => Some(Self::Blue),
            'v' => Some(Self::Violet),
            '?' => None,
            _ => unreachable!(),
        }
    }
}

#[derive(Copy, Clone, PartialEq, Debug)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
