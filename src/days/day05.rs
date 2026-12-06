use crate::*;

pub fn run() {
    assert_eq!(part1("assets/day05_test.txt"), 4268);
    dbg!(part1("assets/day05.txt"));
    assert_eq!(part2("assets/day05_test.txt"), 35332647);
    dbg!(part2("assets/day05.txt"));
}

fn part2(file: &str) -> u64 {
    let buttons = parse_file(file);
    let mut results = HashSet::new();
    all_buttons(0, &buttons, &mut results);
    results.iter().sum()
}

fn all_buttons(start: u64, buttons: &[Button], results: &mut HashSet<u64>) {
    results.insert(start);
    for button in buttons {
        let result = button.press(start);
        if !results.contains(&result) && result < 10000 {
            all_buttons(result, buttons, results);
        }
    }
}

fn part1(file: &str) -> u64 {
    let buttons = parse_file(file);
    let mut results = HashSet::new();
    let result = 0;
    buttons.iter().for_each(|button| {
        let result = button.press(result);
        results.insert(result);

        buttons.iter().for_each(|button| {
            let result = button.press(result);
            results.insert(result);

            buttons.iter().for_each(|button| {
                let result = button.press(result);
                results.insert(result);
            });
        });
    });
    results.iter().sum()
}

fn parse_file(file: &str) -> Vec<Button> {
    let file = read_file(file);
    file.split_whitespace()
        .map(|button| {
            if button == "[bksp]" {
                Button::Backspace
            } else if button == "[oct]" {
                Button::Octal
            } else if let Some(num) = button.strip_circumfix("[/", "]") {
                Button::Divide(num.parse().unwrap())
            } else if let Some(num) = button.strip_circumfix("[*", "]") {
                Button::Multiply(num.parse().unwrap())
            } else if let Some(x) = button.strip_circumfix("[", "]") {
                if let Some((a, b)) = x.split_once("->") {
                    Button::Replace(a.parse().unwrap(), b.parse().unwrap())
                } else {
                    Button::Append(x.parse().unwrap())
                }
            } else {
                unreachable!()
            }
        })
        .collect()
}

impl Button {
    fn press(self, val: u64) -> u64 {
        match self {
            Self::Append(num) => val * 10 + num,
            Self::Multiply(num) => val * num,
            Self::Divide(num) => val / num,
            Self::Replace(a, b) => val
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Self::Octal => format!("{val:o}").parse().unwrap(),
            Self::Backspace => val / 10,
        }
    }
}

#[derive(Copy, Clone, Debug)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}
