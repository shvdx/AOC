use lib_core::Day;

pub struct Day02;

const P1_PROGRAM: &str = "roygbv";

impl Day for Day02 {
    type Input = Vec<char>;
    type OP1 = usize;
    type OP2 = usize;

    fn parse_input(input: &str) -> Self::Input {
        input.chars().collect()
    }

    fn part_1(input: Self::Input) -> Self::OP1 {
        let mut distance = 0usize;

        let mut cur = 0usize;
        for pc in input.into_iter() {
            let Some(pos) = P1_PROGRAM.find(pc) else {
                continue;
            };

            let step = (pos + P1_PROGRAM.len() - 1 - cur) % P1_PROGRAM.len() + 1;
            distance += step;
            cur = pos;
        }

        distance
    }

    fn part_2(input: Self::Input) -> Self::OP2 {
        let mut freq = [0usize; 6];
        for pc in input.iter() {
            freq[P1_PROGRAM.find(*pc).unwrap()] += 1;
        }

        let mut distance = 0usize;
        let mut cur = 0usize;

        for _ in 0..input.len() {
            let pos = (0..6)
                .map(|i| (cur + 6 - i) % 6)
                .find(|&t| freq[t] > 0)
                .unwrap();

            freq[pos] -= 1;
            distance += (pos + 5 - cur) % 6 + 1;
            cur = pos;
        }

        distance
    }
}
