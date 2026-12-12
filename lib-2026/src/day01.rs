use std::collections::HashMap;

use lib_core::Day;

pub struct Day01;

impl Day for Day01 {
    type Input = Vec<u32>;
    type OP1 = u64;
    type OP2 = u64;

    fn parse_input(input: &str) -> Self::Input {
        input
            .lines()
            .map(|l| l.parse().expect("not number"))
            .collect()
    }

    fn part_1(input: Self::Input) -> Self::OP1 {
        let mut mp = Self::get_freq(input);
        mp.sort_by(|(_, a), (_, b)| b.cmp(a));

        let mut out = 1u64;
        for (i, _) in mp.into_iter().take(3) {
            out = out * (i as u64);
        }
        out
    }

    fn part_2(input: Self::Input) -> Self::OP2 {
        let mut mp = Self::get_freq(input);
        mp.sort_by(|(_, a), (_, b)| a.cmp(b));

        let mut out = 1u64;
        for (i, _) in mp.into_iter().take(3) {
            out = out * (i as u64);
        }
        out
    }
}

impl Day01 {
    fn get_freq(input: Vec<u32>) -> Vec<(u32, u32)> {
        let mut mp = HashMap::<u32, u32>::new();
        for i in input.into_iter() {
            mp.entry(i).and_modify(|v| *v += 1).or_insert(1);
        }
        mp.into_iter().collect::<Vec<(u32, u32)>>()
    }
}
