use lib_core::Day;

pub struct Day03;

impl Day for Day03 {
    type Input = Vec<Vec<char>>;
    type OP1 = usize;
    type OP2 = usize;

    fn parse_input(input: &str) -> Self::Input {
        input.lines().map(|s| s.chars().collect()).collect()
    }

    fn part_1(input: Self::Input) -> Self::OP1 {
        let mut sqrs = 0usize;

        for (i, line) in input.iter().enumerate() {
            for (j, _) in line.iter().enumerate().filter(|&(_, c)| c == &'#') {
                for (next_corner, _) in line
                    .into_iter()
                    .enumerate()
                    .skip(j + 1)
                    .filter(|&(_, i)| i == &'#')
                {
                    let dist = next_corner - j;
                    if dist <= 0 {
                        continue;
                    }

                    if i + dist >= input.len() {
                        continue;
                    }

                    if input[i + dist][j] == '#' && input[i + dist][next_corner] == '#' {
                        sqrs += 1;
                    }
                }
            }
        }

        sqrs
    }

    fn part_2(input: Self::Input) -> Self::OP2 {
        let corners: Vec<(isize, isize)> = input
            .iter()
            .enumerate()
            .flat_map(|(r, line)| {
                line.iter()
                    .enumerate()
                    .filter(|&(_, c)| c == &'#')
                    .map(move |(i, _)| (r as isize, i as isize))
            })
            .collect();

        let is_reachable = |r: isize, c: isize| -> bool {
            r >= 0
                && c >= 0
                && input.get(r as usize).and_then(|line| line.get(c as usize)) == Some(&'#')
        };

        let mut sqrs = 0usize;

        for (ar, ac) in corners.iter() {
            for (br, bc) in corners.iter() {
                let (dr, dc) = (br - ar, bc - ac);
                if dc <= 0 || dr < 0 {
                    continue;
                }

                if is_reachable(ar + dc, ac - dr) && is_reachable(br + dc, bc - dr) {
                    sqrs += 1;
                }
            }
        }

        sqrs
    }
}
