use aoc::AoC;
use std::unreachable;

const PATH_ORDER: &str = "roygbvroygbv";

#[derive(Debug, Clone)]
struct MainState {
    program: Vec<Pattern>,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord)]
enum Pattern {
    Red = 6,
    Orange = 5,
    Yellow = 4,
    Green = 3,
    Blue = 2,
    Violet = 1,
}

impl From<char> for Pattern {
    fn from(value: char) -> Self {
        match value {
            'r' => Pattern::Red,
            'o' => Pattern::Orange,
            'y' => Pattern::Yellow,
            'g' => Pattern::Green,
            'b' => Pattern::Blue,
            'v' => Pattern::Violet,
            _ => unreachable!(),
        }
    }
}

impl AoC for MainState {
    fn parse(input: String) -> Self {
        let program = input.trim().chars().map(Pattern::from).collect();
        Self { program }
    }

    fn puzzle_one(&mut self) -> u64 {
        let mut curr_position = 0;
        let order: Vec<_> = PATH_ORDER.chars().map(Pattern::from).collect();

        let mut movement: u64 = 0;
        for instruction in &self.program {
            let mut iter = order.iter().enumerate();
            let find_pattern = |(_i, p): &(usize, &Pattern)| *p == instruction;
            let (i, _p) = iter
                .clone()
                .skip(curr_position + 1)
                .find(find_pattern)
                .unwrap();

            movement += (i as u64) - (curr_position as u64);

            let (i, _p) = iter.find(find_pattern).unwrap();
            curr_position = i;
        }

        movement
    }

    /// Parte 2 requiere una explicacion
    ///
    /// tenemos que maximizar las distancias. Esto nos da una ventaja letal: si estoy en un patron
    /// mi distancia mas larga siempre va a ser el mismo patron o, sino quedan mas, el anterior, y el anterior, etc.
    /// asi que si reordenamos 'el programa' del robot podemos sacar las distancias entre patrones igual a la cantidad
    /// de patrones menos 1 por 6; o sea, si el programa tiene 3 rojos, la distancia que recorre es 12, del primer rojo
    /// al segundo son 6 espacios, del segundo al tercero son 6 mas. De ahi, conviene buscar el violeta, que serian 5
    /// espacios mas, o el azul que serian 4, etc.
    fn puzzle_two(&mut self) -> u64 {
        self.program.push(Pattern::Red); // El programa inicia en rojo, asi que simplemente lo agregamos.
        self.program.sort();
        self.program.reverse(); // Para que inicie en rojo

        // Esta semilla es el orden ideal: desde rojo, hacia violeta, hacia azul, etc.
        let seed: Vec<_> = "rvbgyo".chars().map(Pattern::from).collect();

        let mut movement = 0u64;
        let mut next_distance = 0u64;
        for pattern in seed {
            let count = self.program.iter().filter(|p| (*p).eq(&pattern)).count();

            if count == 0 {
                // No hay violetas por ejemplo, asi que el siguiente paso seria un espacio
                // mas corto (En vez de 5 espacios desde rojo a violeta, son 5 pq vamos desde rojo hacia azul)
                next_distance -= 1u64;
            } else {
                // sumamos la cantidad de nuestros colores mas la distancia de atravesar el color (de rojo a violeta por ejemplo)
                movement += next_distance + (count - 1) as u64 * 6u64;
                next_distance = 5u64; // esto es lo que esperamos costara cruzar el siguiente color.
            }
        }

        movement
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
        let input = String::from("obbvb");

        let mut state = MainState::parse(input);

        assert_eq!(16, state.puzzle_one());
    }

    #[test]
    fn puzzle_two_example() {
        let input = String::from("rybryb");

        let mut state = MainState::parse(input);

        assert_eq!(32, state.puzzle_two());
    }
}
