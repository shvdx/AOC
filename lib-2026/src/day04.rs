use lib_core::Day;

pub struct Day04;

impl Day for Day04 {
    type Input = Vec<String>;
    type OP1 = usize;
    type OP2 = usize;

    fn parse_input(input: &str) -> Self::Input {
        input.lines().map(str::to_owned).collect()
    }

    fn part_1(input: Self::Input) -> Self::OP1 {
        input
            .iter()
            .map(String::as_bytes)
            .fold(0usize, |acc, line| min_repeat_length(line) + acc)
    }

    fn part_2(input: Self::Input) -> Self::OP2 {
        let line = input.join("");
        min_repeat_length(line.as_bytes())
    }
}

fn min_repeat_length(line: &[u8]) -> usize {
    let n = line.len();

    (1..=n)
        .find(|&k| {
            let mut seen: Vec<Option<u8>> = vec![None; k];
            line.iter().enumerate().all(|(i, &c)| {
                if c == b'?' {
                    return true;
                }

                match seen[i % k] {
                    Some(p) => p == c,
                    None => {
                        seen[i % k] = Some(c);
                        true
                    }
                }
            })
        })
        .unwrap_or(0)
}
