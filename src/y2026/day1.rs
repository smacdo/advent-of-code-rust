use advent_of_code_data as aoc;
use anyhow::Context;
use ube::{counter::Counter, utils::find_ints};
use yuletide as yt;

use linkme::distributed_slice;

use crate::SOLVERS;

#[distributed_slice(SOLVERS)]
static SOLVER: yt::SolverAutoRegister = yt::SolverAutoRegister {
    modpath: std::module_path!(),
    part_one: yt::SolverPart {
        func: day_1_1,
        examples: &[yt::Example {
            input:
                "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76",
            expected: aoc::Answer::Int(186276),
        }],
    },
    part_two: yt::SolverPart {
        func: day_1_2,
        examples: &[yt::Example {
            input:
                "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76",
            expected: aoc::Answer::Int(193050),
        }],
    },
};

fn count_ids(input: &str) -> yt::Result<Counter<usize>> {
    let mut count = Counter::new();

    for id in find_ints::<usize>(input).context("failed to parse input as list of ints")? {
        count.add(id);
    }

    Ok(count)
}

pub fn day_1_1(args: &yt::SolverArgs) -> yt::Result<aoc::Answer> {
    let count = count_ids(args.input)?;
    let sum = count
        .most_common()
        .iter()
        .take(3)
        .fold(1, |acc, (id, _count)| acc * *id);

    Ok(sum.into())
}

pub fn day_1_2(args: &yt::SolverArgs) -> yt::Result<aoc::Answer> {
    let count = count_ids(args.input)?;
    let sum = count
        .most_common()
        .iter()
        .rev()
        .take(3)
        .fold(1, |acc, (id, _count)| acc * *id);

    Ok(sum.into())
}
