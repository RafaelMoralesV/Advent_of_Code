use std::collections::HashSet;

use aoc::AoC;
use itertools::Itertools;

use crate::point::Point;

mod point;

#[derive(Clone, Debug)]
struct MainState {
    forest: Vec<Vec<bool>>, // true = has a tree
}

impl AoC for MainState {
    fn parse(input: String) -> Self {
        let forest = input
            .lines()
            .map(|line| line.chars().map(|c| c.eq(&'#')).collect())
            .collect();
        Self { forest }
    }

    fn puzzle_one(&mut self) -> u64 {
        let mut squares_found = 0u64;

        let trees: Vec<_> = self
            .forest
            .iter()
            .enumerate()
            .flat_map(|(x, row)| {
                row.iter()
                    .enumerate()
                    .filter_map(move |(y, has_tree)| has_tree.then_some((x, y)))
            })
            .collect();

        for (x, y) in trees.iter() {
            let trees_in_row: Vec<_> = trees.iter().filter(|(x1, y1)| y == y1 && x1 > x).collect();

            for (x1, _y1) in trees_in_row {
                let diff = x1 - x;
                let left_corner = trees.iter().any(|(x2, y2)| x2 == x && *y2 == y + diff);
                let right_corner = trees
                    .iter()
                    .any(|(x2, y2)| *x2 == x + diff && *y2 == y + diff);

                if left_corner && right_corner {
                    squares_found += 1u64;
                }
            }
        }

        squares_found
    }

    fn puzzle_two(&mut self) -> u64 {
        let mut squares_found = 0u64;

        let trees: HashSet<Point> = self
            .forest
            .iter()
            .enumerate()
            .flat_map(|(x, row)| {
                row.iter().enumerate().filter_map(move |(y, has_tree)| {
                    has_tree.then_some(Point {
                        x: x as isize,
                        y: y as isize,
                    })
                })
            })
            .collect();

        for pair in trees.iter().combinations(2) {
            let (a, b) = (pair[0], pair[1]);
            let side = b - a;

            for rot in [Point::new(-side.y, side.x), Point::new(side.y, -side.x)] {
                if trees.contains(&(a + &rot)) && trees.contains(&(b + &rot)) {
                    squares_found += 1;
                }
            }
        }

        squares_found / 4
    }
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("Input file is present and intact");
    let mut state = MainState::parse(input);

    print!("\n\tpuzzle one: > {}\n", state.clone().puzzle_one());

    print!("\n\tpuzzle two: > {}\n", state.puzzle_two());
}

#[cfg(test)]
mod test {
    use super::*;

    fn make_p1_test<S: Into<String>>(input: S, value: u64) {
        let input = input.into();
        let mut state = MainState::parse(input);
        assert_eq!(value, state.puzzle_one())
    }

    fn make_p2_test<S: Into<String>>(input: S, value: u64) {
        let input = input.into();
        let mut state = MainState::parse(input);
        assert_eq!(value, state.puzzle_two())
    }

    #[test]
    fn puzzle_one_example() {
        make_p1_test("#...#\n.....\n.....\n.....\n#...#", 1);
        make_p1_test(".#..#\n.....\n.....\n.#..#\n.....", 1);
        make_p1_test(".....\n.....\n.##..\n.##..\n.....", 1);
        make_p1_test("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1);

        make_p1_test("#..#\n.##.\n.##.\n#..#", 2);
        make_p1_test("#...#\n.....\n..#.#\n.....\n#.#.#", 2);
        make_p1_test(
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
            2,
        );
        make_p1_test(".##..\n.##.#\n.....\n#.##.\n..##.", 2);

        make_p1_test("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5);

        make_p1_test("#####\n#####\n#####\n#####\n#####", 30);
    }

    #[test]
    fn puzzle_two_example() {
        make_p2_test("#...#\n.....\n.....\n.....\n#...#", 1);
        make_p2_test(".#...\n....#\n.....\n#....\n...#.", 1);
        make_p2_test("..#..\n.....\n#...#\n.....\n..#..", 1);
        make_p2_test(
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
            1,
        );

        make_p2_test(
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
            6,
        );
        make_p2_test(
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
            6,
        );

        make_p2_test("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5);
        make_p2_test(
            "#######\n#######\n#######\n#######\n#######\n#######\n#######",
            196,
        );
    }
}
