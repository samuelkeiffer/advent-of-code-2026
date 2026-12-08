use crate::*;
use z3::{
    Solver,
    ast::{Int, Real},
};

pub fn run() {
    assert_eq!(part1("assets/day07_test.txt"), Vec2::new(10185, 13797));
    dbg!(part1("assets/day07.txt"));
    // assert_eq!(part2("assets/day07_test.txt"), 0);
    dbg!(part2("assets/day07.txt"));
}

fn part2(file: &str) -> Vec2<i64> {
    let instructions = parse_file(file);
    let mut variables: HashMap<String, _> = HashMap::new();
    let solver = Solver::new();
    for (location, instruction) in instructions {
        let loc_x = location.to_string() + "_x";
        let loc_y = location.to_string() + "_y";
        if !variables.contains_key(&loc_x) {
            variables.insert(loc_x.clone(), Real::fresh_const(&loc_x));
        }
        if !variables.contains_key(&loc_y) {
            variables.insert(loc_y.clone(), Real::fresh_const(&loc_y));
        }
        match instruction {
            Location::Absolute(pos) => {
                let loc_var_x = variables.get(&loc_x).unwrap();
                let loc_var_y = variables.get(&loc_y).unwrap();
                solver.assert(loc_var_x.eq(Real::from_int(&Int::from_i64(pos.x))));
                solver.assert(loc_var_y.eq(Real::from_int(&Int::from_i64(pos.y))));
            }
            Location::Relative(reference, offset) => {
                let ref_x = reference.to_string() + "_x";
                let ref_y = reference.to_string() + "_y";
                if !variables.contains_key(&ref_x) {
                    variables.insert(ref_x.clone(), Real::fresh_const(&ref_x));
                }
                if !variables.contains_key(&ref_y) {
                    variables.insert(ref_y.clone(), Real::fresh_const(&ref_y));
                }
                let loc_var_x = variables.get(&loc_x).unwrap();
                let loc_var_y = variables.get(&loc_y).unwrap();
                let ref_var_x = variables.get(&ref_x).unwrap();
                let ref_var_y = variables.get(&ref_y).unwrap();
                solver.assert((ref_var_x + Real::from_int(&Int::from_i64(offset.x))).eq(loc_var_x));
                solver.assert((ref_var_y + Real::from_int(&Int::from_i64(offset.y))).eq(loc_var_y));
            }
            Location::Midpoint(a, b) => {
                let a_x = a.to_string() + "_x";
                let a_y = a.to_string() + "_y";
                let b_x = b.to_string() + "_x";
                let b_y = b.to_string() + "_y";
                if !variables.contains_key(&a_x) {
                    variables.insert(a_x.clone(), Real::fresh_const(&a_x));
                }
                if !variables.contains_key(&a_y) {
                    variables.insert(a_y.clone(), Real::fresh_const(&a_y));
                }
                if !variables.contains_key(&b_x) {
                    variables.insert(b_x.clone(), Real::fresh_const(&b_x));
                }
                if !variables.contains_key(&b_y) {
                    variables.insert(b_y.clone(), Real::fresh_const(&b_y));
                }
                let loc_var_x = variables.get(&loc_x).unwrap();
                let loc_var_y = variables.get(&loc_y).unwrap();
                let a_var_x = variables.get(&a_x).unwrap();
                let a_var_y = variables.get(&a_y).unwrap();
                let b_var_x = variables.get(&b_x).unwrap();
                let b_var_y = variables.get(&b_y).unwrap();
                solver
                    .assert((a_var_x + b_var_x).eq(loc_var_x * Real::from_int(&Int::from_i64(2))));
                solver
                    .assert((a_var_y + b_var_y).eq(loc_var_y * Real::from_int(&Int::from_i64(2))));
            }
        }
    }
    if let Some(soln) = solver
        .solutions(
            [variables.get("X_x").unwrap(), variables.get("X_y").unwrap()],
            false,
        )
        .next()
    {
        Vec2::new(soln[0].approx_f64() as i64, soln[1].approx_f64() as i64)
    } else {
        panic!()
    }
}

fn part1(file: &str) -> Vec2<i64> {
    let instructions = parse_file(file);
    locate(&instructions, "SHOVEL")
}

fn locate(instructions: &[(String, Location)], location: &str) -> Vec2<i64> {
    if let Some(instruction) = instructions
        .iter()
        .find_map(|(pos, instr)| if pos == location { Some(instr) } else { None })
    {
        match instruction {
            Location::Absolute(loc) => *loc,
            Location::Relative(reference, offset) => locate(instructions, reference) + *offset,
            Location::Midpoint(a, b) => (locate(instructions, a) + locate(instructions, b)) / 2,
        }
    } else {
        dbg!(&location);
        unreachable!()
    }
}

#[derive(Debug)]
enum Location {
    Absolute(Vec2<i64>),
    Relative(String, Vec2<i64>),
    Midpoint(String, String),
}

fn parse_file(file: &str) -> Vec<(String, Location)> {
    let file = read_file(file);
    let regex_abs = Regex::new(r"(.*) is at (.*),(.*)").unwrap();
    let regex_rel = Regex::new(r"(.*) is (.*),(.*) from (.*)").unwrap();
    let regex_mid = Regex::new(r"(.*) is between (.*) and (.*)").unwrap();
    file.lines()
        .filter_map(|line| {
            if let Some(captures) = regex_abs.captures(line) {
                Some((
                    captures[1].to_string(),
                    Location::Absolute(Vec2::new(
                        captures[2].parse().unwrap(),
                        captures[3].parse().unwrap(),
                    )),
                ))
            } else if let Some(captures) = regex_rel.captures(line) {
                Some((
                    captures[1].to_string(),
                    Location::Relative(
                        captures[4].to_string(),
                        Vec2::new(captures[2].parse().unwrap(), captures[3].parse().unwrap()),
                    ),
                ))
            } else {
                regex_mid.captures(line).map(|captures| {
                    (
                        captures[1].to_string(),
                        Location::Midpoint(captures[2].to_string(), captures[3].to_string()),
                    )
                })
            }
        })
        .collect()
}
