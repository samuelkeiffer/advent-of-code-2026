use crate::*;

pub fn run() {
    assert_eq!(part1("assets/day09_test.txt"), 290521);
    assert_eq!(part1("assets/day09_test2.txt"), 1853455);
    dbg!(part1("assets/day09.txt"));
    assert_eq!(part2("assets/day09_test.txt"), 662985);
    assert_eq!(part2("assets/day09_test2.txt"), 2663193);
    dbg!(part2("assets/day09.txt"));
}

fn part2(file: &str) -> u64 {
    let mut board = parse_file(file);
    fill_req_traces(&mut board);
    loop {
        let init_count = remaining_count(&board);
        for i in 0..board.len() {
            for j in 0..board[0].len() {
                if board[i][j].is_none() {
                    let mut possible = 0;
                    let mut last_possible = None;
                    for trace in valid_traces(&board, i, j) {
                        let mut test = board.clone();
                        test[i][j] = Some(trace);
                        fill_req_traces(&mut test);
                        if !illegal_board(&test, false) {
                            possible += 1;
                            last_possible = Some(trace);
                        }
                    }
                    if possible == 1 {
                        board[i][j] = last_possible;
                        fill_req_traces(&mut board);
                    }
                }
            }
        }
        if init_count == remaining_count(&board) {
            break;
        }
    }
    if remaining_count(&board) > 0 {
        panic!();
    }
    board
        .iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(j, trace)| trace.map_or(0, |t| t.cost(i, j)))
                .sum::<u64>()
        })
        .sum()
}

fn remaining_count(board: &[Vec<Option<Trace>>]) -> usize {
    board
        .iter()
        .map(|row| row.iter().filter(|trace| trace.is_none()).count())
        .sum::<usize>()
}

fn illegal_board(board: &[Vec<Option<Trace>>], dbg: bool) -> bool {
    let mut circuits = vec![vec![None; board[0].len()]; board.len()];
    let mut circuit = 1;
    let mut count = 0;
    let mut impossible_trace = false;
    board.iter().enumerate().for_each(|(i, row)| {
        row.iter().enumerate().for_each(|(j, _)| {
            if circuits[i][j].is_none() {
                let mut complete = true;
                flood_fill(board, &mut complete, &mut circuits, i, j, circuit);
                if circuits[i][j].unwrap_or(0) > 0 {
                    circuit += 1;
                    if complete {
                        count += 1;
                    }
                }
            }
            if board[i][j].is_none() && valid_traces(board, i, j).next().is_none() {
                impossible_trace = true;
            }
        })
    });
    if dbg {
        debug(board);
        // circuits.iter().for_each(|row| {
        //     println!("{}", row.iter().map(|c| c.unwrap_or(0).to_string()/* + "\t"*/).collect::<String>());
        // });
        dbg!(count);
    }
    count > 1 || (count == 1 && circuit > 2) || impossible_trace
}

fn flood_fill(
    board: &[Vec<Option<Trace>>],
    complete: &mut bool,
    circuits: &mut Vec<Vec<Option<u16>>>,
    i: usize,
    j: usize,
    circuit: u16,
) {
    if let Some(circuit) = circuits[i][j] {
        if circuit == 0 {
            *complete = false;
        }
        return;
    }
    match board[i][j] {
        Some(Trace::No) => {
            circuits[i][j] = Some(0);
        }
        None => {
            *complete = false;
            circuits[i][j] = Some(0);
        }
        Some(Trace::Ver) => {
            circuits[i][j] = Some(circuit);
            flood_fill(board, complete, circuits, i - 1, j, circuit);
            flood_fill(board, complete, circuits, i + 1, j, circuit);
        }
        Some(Trace::Hor) => {
            circuits[i][j] = Some(circuit);
            flood_fill(board, complete, circuits, i, j - 1, circuit);
            flood_fill(board, complete, circuits, i, j + 1, circuit);
        }
        Some(Trace::Br) => {
            circuits[i][j] = Some(circuit);
            flood_fill(board, complete, circuits, i + 1, j, circuit);
            flood_fill(board, complete, circuits, i, j + 1, circuit);
        }
        Some(Trace::Bl) => {
            circuits[i][j] = Some(circuit);
            flood_fill(board, complete, circuits, i + 1, j, circuit);
            flood_fill(board, complete, circuits, i, j - 1, circuit);
        }
        Some(Trace::Ar) => {
            circuits[i][j] = Some(circuit);
            flood_fill(board, complete, circuits, i - 1, j, circuit);
            flood_fill(board, complete, circuits, i, j + 1, circuit);
        }
        Some(Trace::Al) => {
            circuits[i][j] = Some(circuit);
            flood_fill(board, complete, circuits, i - 1, j, circuit);
            flood_fill(board, complete, circuits, i, j - 1, circuit);
        }
    }
}

fn valid_traces(
    board: &[Vec<Option<Trace>>],
    row: usize,
    col: usize,
) -> impl Iterator<Item = Trace> {
    [
        Trace::Ver,
        Trace::Hor,
        Trace::Br,
        Trace::Bl,
        Trace::Ar,
        Trace::Al,
    ]
    .into_iter()
    .filter(move |t| trace_valid(board, row, col, *t))
}

fn trace_valid(board: &[Vec<Option<Trace>>], row: usize, col: usize, trace: Trace) -> bool {
    let up = if row == 0 {
        Some(false)
    } else {
        board[row - 1][col].map(|t| t.down())
    };
    let down = if row == board.len() - 1 {
        Some(false)
    } else {
        board[row + 1][col].map(|t| t.up())
    };
    let left = if col == 0 {
        Some(false)
    } else {
        board[row][col - 1].map(|t| t.right())
    };
    let right = if col == board[0].len() - 1 {
        Some(false)
    } else {
        board[row][col + 1].map(|t| t.left())
    };
    match trace {
        Trace::No => unreachable!(),
        Trace::Ver => {
            up.is_none_or(|x| x)
                && down.is_none_or(|x| x)
                && left.is_none_or(|x| !x)
                && right.is_none_or(|x| !x)
        }
        Trace::Hor => {
            up.is_none_or(|x| !x)
                && down.is_none_or(|x| !x)
                && left.is_none_or(|x| x)
                && right.is_none_or(|x| x)
        }
        Trace::Br => {
            up.is_none_or(|x| !x)
                && down.is_none_or(|x| x)
                && left.is_none_or(|x| !x)
                && right.is_none_or(|x| x)
        }
        Trace::Bl => {
            up.is_none_or(|x| !x)
                && down.is_none_or(|x| x)
                && left.is_none_or(|x| x)
                && right.is_none_or(|x| !x)
        }
        Trace::Ar => {
            up.is_none_or(|x| x)
                && down.is_none_or(|x| !x)
                && left.is_none_or(|x| !x)
                && right.is_none_or(|x| x)
        }
        Trace::Al => {
            up.is_none_or(|x| x)
                && down.is_none_or(|x| !x)
                && left.is_none_or(|x| x)
                && right.is_none_or(|x| !x)
        }
    }
}

fn fill_req_traces(board: &mut [Vec<Option<Trace>>]) {
    loop {
        let mut changed = false;
        for i in 0..board.len() {
            for j in 0..board[0].len() {
                if board[i][j].is_none()
                    && let Some(req_trace) = req_trace(board, i, j)
                {
                    board[i][j] = Some(req_trace);
                    changed = true
                }
            }
        }
        if !changed {
            break;
        }
    }
}

fn part1(file: &str) -> u64 {
    let mut board = parse_file(file);
    fill_req_traces(&mut board);
    board
        .iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(j, trace)| trace.map_or(0, |t| t.cost(i, j)))
                .sum::<u64>()
        })
        .sum()
}

fn req_trace(board: &[Vec<Option<Trace>>], row: usize, col: usize) -> Option<Trace> {
    let up = if row == 0 {
        Some(false)
    } else {
        board[row - 1][col].map(|t| t.down())
    };
    let down = if row == board.len() - 1 {
        Some(false)
    } else {
        board[row + 1][col].map(|t| t.up())
    };
    let left = if col == 0 {
        Some(false)
    } else {
        board[row][col - 1].map(|t| t.right())
    };
    let right = if col == board[0].len() - 1 {
        Some(false)
    } else {
        board[row][col + 1].map(|t| t.left())
    };
    match (up, down, left, right) {
        (Some(true), Some(true), _, _) => Some(Trace::Ver),
        (_, _, Some(false), Some(false)) => Some(Trace::Ver),
        (_, _, Some(true), Some(true)) => Some(Trace::Hor),
        (Some(false), Some(false), _, _) => Some(Trace::Hor),
        (_, Some(true), _, Some(true)) => Some(Trace::Br),
        (Some(false), _, Some(false), _) => Some(Trace::Br),
        (_, Some(true), Some(true), _) => Some(Trace::Bl),
        (Some(false), _, _, Some(false)) => Some(Trace::Bl),
        (Some(true), _, _, Some(true)) => Some(Trace::Ar),
        (_, Some(false), Some(false), _) => Some(Trace::Ar),
        (Some(true), _, Some(true), _) => Some(Trace::Al),
        (_, Some(false), _, Some(false)) => Some(Trace::Al),
        _ => None,
    }
}

fn debug(board: &[Vec<Option<Trace>>]) {
    let dbg_trace = |trace| match trace {
        Some(Trace::No) => '#',
        None => '.',
        Some(Trace::Ver) => '|',
        Some(Trace::Hor) => '-',
        Some(Trace::Br) => 'F',
        Some(Trace::Bl) => '7',
        Some(Trace::Ar) => 'L',
        Some(Trace::Al) => 'J',
    };
    for row in board.iter() {
        println!("{}", row.iter().map(|t| dbg_trace(*t)).collect::<String>());
    }
}

impl Trace {
    fn up(self) -> bool {
        matches!(self, Trace::Ver | Trace::Ar | Trace::Al)
    }

    fn down(self) -> bool {
        matches!(self, Trace::Ver | Trace::Br | Trace::Bl)
    }

    fn left(self) -> bool {
        matches!(self, Trace::Hor | Trace::Al | Trace::Bl)
    }

    fn right(self) -> bool {
        matches!(self, Trace::Hor | Trace::Ar | Trace::Br)
    }

    fn cost(self, row: usize, col: usize) -> u64 {
        let base = match self {
            Trace::No => 0,
            Trace::Ver => 2,
            Trace::Hor => 3,
            Trace::Br => 5,
            Trace::Bl => 7,
            Trace::Ar => 11,
            Trace::Al => 13,
        };
        let mult = 1 + row as u64 + col as u64 * 1000;
        base * mult
    }
}

fn parse_file(file: &str) -> Vec<Vec<Option<Trace>>> {
    let file = read_file(file);
    file.lines()
        .map(|line| {
            line.chars()
                .map(|ch| match ch {
                    '#' => Some(Trace::No),
                    '.' => None,
                    '|' => Some(Trace::Ver),
                    '-' => Some(Trace::Hor),
                    'F' => Some(Trace::Br),
                    '7' => Some(Trace::Bl),
                    'L' => Some(Trace::Ar),
                    'J' => Some(Trace::Al),
                    _ => unreachable!(),
                })
                .collect()
        })
        .collect()
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
enum Trace {
    No,
    Ver,
    Hor,
    Br,
    Bl,
    Ar,
    Al,
}
