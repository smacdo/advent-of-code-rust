use advent_of_code_data as aoc;
use yuletide as yt;

use linkme::distributed_slice;

use crate::SOLVERS;

#[distributed_slice(SOLVERS)]
static SOLVER: yt::SolverAutoRegister = yt::SolverAutoRegister {
    modpath: std::module_path!(),
    part_one: yt::SolverPart {
        func: day_2_1,
        examples: &[
            yt::Example {
                input: "roygbv",
                expected: aoc::Answer::Int(11),
            },
            yt::Example {
                input: "vbgyor",
                expected: aoc::Answer::Int(30),
            },
            yt::Example {
                input: "vvvvvv",
                expected: aoc::Answer::Int(35),
            },
        ],
    },
    part_two: yt::SolverPart {
        func: day_2_2,
        examples: &[
            yt::Example {
                input: "rybryb",
                expected: aoc::Answer::Int(32),
            },
            yt::Example {
                input: "vrvbvg",
                expected: aoc::Answer::Int(33),
            },
            yt::Example {
                input: "groovyyoyo",
                expected: aoc::Answer::Int(55),
            },
            yt::Example {
                input: "roygbvroygbvroygbv",
                expected: aoc::Answer::Int(103),
            },
        ],
    },
};

pub fn day_2_1(args: &yt::SolverArgs) -> yt::Result<aoc::Answer> {
    let mut sum = 0; // TODO: can probably use fold w/ accumulate.
    let mut waypoint = Color::Red;

    for i in parse_str(args.input) {
        sum += distance(waypoint, i);
        waypoint = i;
    }

    Ok(sum.into())
}

pub fn day_2_2(args: &yt::SolverArgs) -> yt::Result<aoc::Answer> {
    let mut sum = 0; // TODO: can probably use fold w/ accumulate.
    let mut waypoint = Color::Red;

    for i in optimize(&parse_str(args.input)) {
        sum += distance(waypoint, i);
        waypoint = i;
    }

    Ok(sum.into())
}

#[repr(usize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

impl Color {
    fn parse(c: char) -> Option<Color> {
        match c {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            _ => None,
        }
    }
}

fn parse_str(instructions: &str) -> Vec<Color> {
    instructions
        .trim()
        .chars()
        .map(|c| Color::parse(c).expect("char must be valid color"))
        .collect()
}

fn distance(current: Color, instruction: Color) -> usize {
    let start = current as usize;
    let dest = instruction as usize;

    if dest > start {
        dest - start
    } else {
        Color::Violet as usize - start + dest
    }
}

fn optimize(instructions: &[Color]) -> Vec<Color> {
    const DEBUG: bool = false;
    let mut result = instructions.to_vec();
    let mut prev = Color::Red;

    if DEBUG {
        println!("START {instructions:?}");
    }

    for i in 0..(result.len() - 1) {
        let best_index = result
            .iter()
            .enumerate()
            .skip(i)
            .max_by_key(|(idx, color)| {
                if DEBUG {
                    println!(
                        "\t{idx} {prev:?} -> {color:?} => {}",
                        distance(prev, **color)
                    );
                }

                distance(prev, **color)
            })
            .map(|(idx, _color)| idx)
            .unwrap();

        if DEBUG {
            println!(
                "{i}: prev = {prev:?}, best = {:?} ({best_index})",
                result[best_index]
            );
        }

        result.swap(i, best_index);

        if DEBUG {
            println!("{result:?}",);
        }

        prev = result[i];
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance() {
        assert_eq!(distance(Color::Red, Color::Orange), 1);
        assert_eq!(distance(Color::Orange, Color::Blue), 3);
        assert_eq!(distance(Color::Blue, Color::Blue), 6);
        assert_eq!(distance(Color::Blue, Color::Violet), 1);
        assert_eq!(distance(Color::Violet, Color::Blue), 5);

        assert_eq!(distance(Color::Red, Color::Red), 6);
    }

    #[test]
    fn test_optimize() {
        assert_eq!(optimize(&parse_str("r")), parse_str("r"));
        assert_eq!(optimize(&parse_str("rr")), parse_str("rr"));
        assert_eq!(optimize(&parse_str("rrr")), parse_str("rrr"));

        assert_eq!(optimize(&parse_str("rybryb")), parse_str("rrbbyy"));
        assert_eq!(optimize(&parse_str("vrvbvg")), parse_str("rvvvbg"));
    }
}
