use std::collections::HashMap;
use aoc::AoC;

#[derive(Clone, Debug)]
struct MainState {
    pub ids: Vec<u64>,
}

impl AoC for MainState {
    fn parse(input: String) -> Self {
        let ids = input.lines().map(|l| l.parse().unwrap()).collect();
        Self { ids }
    }

    fn puzzle_one(&mut self) -> u64 {
        let mut map = HashMap::new();
        for id in self.ids.iter() {
            let entry: &mut usize = map.entry(id).or_default();
            *entry = *entry + 1;
        }

        let mut ids: Vec<_> = map.into_iter().map(|(id, freq)| (id, freq)).collect();
        ids.sort_by(|a, b| a.1.cmp(&b.1));
        ids.reverse();

        ids[..3].iter().fold(1, |acc, v| v.0 * acc)
    }

    fn puzzle_two(&mut self) -> u64 {
        let mut map = HashMap::new();
        for id in self.ids.iter() {
            let entry: &mut usize = map.entry(id).or_default();
            *entry = *entry + 1;
        }

        let mut ids: Vec<_> = map.into_iter().map(|(id, freq)| (id, freq)).collect();
        ids.sort_by(|a, b| a.1.cmp(&b.1));

        ids[..3].iter().fold(1, |acc, v| v.0 * acc)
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

    #[test]
    fn puzzle_one_example() {
        let input =
            std::fs::read_to_string("example_input.txt").expect("Input file is present and intact");

        let mut state = MainState::parse(input);

        assert_eq!(186276, state.puzzle_one());
    }

    #[test]
    fn puzzle_two_example() {
        let input =
            std::fs::read_to_string("example_input.txt").expect("Input file is present and intact");

        let mut state = MainState::parse(input);

        assert_eq!(193050, state.puzzle_two());
    }
}
