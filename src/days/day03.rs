use crate::*;

pub fn run() {
    // assert_eq!(part1("assets/day03_test.txt"), 1);
    dbg!(part1("assets/day03.txt"));
    assert_eq!(part2("assets/day03_test.txt"), 1);
    dbg!(part2("assets/day03.txt"));
}

fn part2(file: &str) -> u64 {
    let map = parse_file(file);
    let trees = trees(&map);
    let mut squares = 0;
    for (i, tree) in trees.iter().enumerate() {
        for tree_b in trees.iter().skip(i + 1) {
            let dr = tree_b.0 as i64 - tree.0 as i64;
            let dc = tree_b.1 as i64 - tree.1 as i64;
            if dr < 0 || dc <= 0 {
                continue;
            }
            let test1_r = tree_b.0 as i64 + dc;
            let test1_c = tree_b.1 as i64 - dr;
            let test2_r = test1_r - dr;
            let test2_c = test1_c - dc;
            if test1_c < 0
                || test1_r < 0
                || test2_c < 0
                || test2_r < 0
                || test1_r >= map.len() as i64
                || test2_r >= map.len() as i64
                || test1_c >= map[0].len() as i64
                || test2_c >= map[0].len() as i64
            {
                continue;
            }
            let corner_test_1 = (test1_r as usize, test1_c as usize);
            let corner_test_2 = (test2_r as usize, test2_c as usize);
            if trees.contains(&corner_test_1) && trees.contains(&corner_test_2) {
                squares += 1;
            }
        }
    }
    squares
}

fn part1(file: &str) -> usize {
    let map = parse_file(file);
    let trees = trees(&map);
    let mut squares = HashSet::new();
    for (i, tree) in trees.iter().enumerate() {
        for tree_b in trees.iter().skip(i + 1) {
            if tree.0 == tree_b.0 || tree.1 == tree_b.1 {
                continue;
            } else if tree.0.max(tree_b.0) - tree.0.min(tree_b.0)
                == tree.1.max(tree_b.1) - tree.1.min(tree_b.1)
            {
                let corner_test_1 = (tree.0, tree_b.1);
                let corner_test_2 = (tree_b.0, tree.1);
                if trees.contains(&corner_test_1) && trees.contains(&corner_test_2) {
                    let top_left = (tree.0.min(tree_b.0), tree.1.min(tree_b.1));
                    let bot_right = (tree.0.max(tree_b.0), tree.1.max(tree_b.1));
                    squares.insert((top_left, bot_right));
                }
            }
        }
    }
    squares.len()
}

fn parse_file(file: &str) -> Vec<Vec<bool>> {
    let file = read_file(file);
    file.lines()
        .map(|row| {
            row.chars()
                .map(|c| match c {
                    '#' => true,
                    '.' => false,
                    _ => unreachable!(),
                })
                .collect()
        })
        .collect()
}

fn trees(map: &[Vec<bool>]) -> Vec<(usize, usize)> {
    map.iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(j, tree)| tree.then_some((i, j)))
        })
        .collect()
}
