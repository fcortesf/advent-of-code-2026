// After hours of trying to avoid a solver,
// I gave up and used Z3.
use std::fs;
use z3::{ast::{Real, Bool}, Solver, SatResult};

type Point = (Real, Real);

fn main() {
    let content = fs::read_to_string("inputs/day07.txt")
        .expect("Failed to read input file");

    println!("Part 2: {:?}", solve(&content, "X"));
}

fn point(name: &str) -> Point {
    (
        Real::new_const(format!("{name}_x")),
        Real::new_const(format!("{name}_y")),
    )
}

fn real(value: i64) -> Real {
    Real::from_rational(value, 1)
}

fn solve(content: &str, target: &str) -> (i64, i64) {
    let solver = Solver::new();

    for line in content.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (name, instruction) = line.split_once(" is ").unwrap();
        let (x, y) = point(name);

        if let Some(position) = instruction.strip_prefix("at ") {
            let (px, py) = parse_coordinates(position);

            solver.assert(x.eq(real(px)));
            solver.assert(y.eq(real(py)));

        } else if let Some(points) = instruction.strip_prefix("between ") {
            let (a, b) = points.split_once(" and ").unwrap();

            let (ax, ay) = point(a);
            let (bx, by) = point(b);

            solver.assert((&x * real(2)).eq(&ax + &bx));
            solver.assert((&y * real(2)).eq(&ay + &by));

        } else {
            let (offset, origin) = instruction.split_once(" from ").unwrap();
            let (dx, dy) = parse_coordinates(offset);
            let (ox, oy) = point(origin);

            solver.assert(x.eq(&ox + real(dx)));
            solver.assert(y.eq(&oy + real(dy)));
        }
    }

    assert_eq!(solver.check(), SatResult::Sat);

    let model = solver.get_model().unwrap();
    let (x, y) = point(target);

    let rx = model.eval(&x, true).unwrap();
    let ry = model.eval(&y, true).unwrap();

    // Verify that the target has a unique solution.
    solver.assert(Bool::or(&[
        x.eq(&rx).not(),
        y.eq(&ry).not(),
    ]));

    assert_eq!(solver.check(), SatResult::Unsat);

    let (nx, dx) = rx.as_rational().unwrap();
    let (ny, dy) = ry.as_rational().unwrap();

    assert_eq!(dx, 1);
    assert_eq!(dy, 1);

    (nx, ny)
}

fn parse_coordinates(input: &str) -> (i64, i64) {
    let (x, y) = input.split_once(',').unwrap();

    (x.parse().unwrap(), y.parse().unwrap())
}