use std::collections::HashSet;

use lib_core::Day;

pub enum Button {
    Std(usize),
    Mul(usize),
    Div(usize),
    Replace { from: String, to: String },
    Oct,
    Del,
}

impl Button {
    fn parse(token: &str) -> Self {
        match token.trim_prefix('[').trim_suffix(']') {
            "oct" => Self::Oct,
            "bksp" => Self::Del,
            tok if tok.starts_with('*') => Self::Mul(tok[1..].parse().unwrap()),
            tok if tok.starts_with('/') => Self::Div(tok[1..].parse().unwrap()),
            tok => match tok.split_once("->") {
                Some((from, to)) => Self::Replace {
                    from: from.to_owned(),
                    to: to.to_owned(),
                },
                None => Self::Std(tok.parse().unwrap()),
            },
        }
    }

    fn apply(&self, n: usize) -> usize {
        match self {
            Button::Std(a) => {
                if n == 0 {
                    *a
                } else {
                    (n * 10) + a
                }
            }
            Button::Mul(a) => n * a,
            Button::Div(a) => n / a,
            Button::Replace { from, to } => {
                n.to_string().replace(from.as_str(), &to).parse().unwrap()
            }
            Button::Oct => format!("{n:o}").parse().unwrap(),
            Button::Del => n / 10,
        }
    }

    fn apply_capped(&self, n: usize) -> Option<usize> {
        let val = match self {
            Self::Mul(a) => n.checked_mul(*a)?,
            Self::Div(a) => n.checked_div(*a)?,
            Self::Del => n / 10,
            Self::Std(_) | Self::Replace { .. } | Self::Oct => {
                let s = match self {
                    Self::Std(a) => {
                        if n == 0 {
                            a.to_string()
                        } else {
                            format!("{n}{a}")
                        }
                    }
                    Self::Replace { from, to } => n.to_string().replace(from.as_str(), &to),
                    Self::Oct => format!("{n:o}"),
                    _ => unreachable!(),
                };

                let digits = s.trim_start_matches('0');
                if digits.len() > 4 {
                    return None;
                }

                s.parse().unwrap()
            }
        };

        (val <= 9999).then_some(val)
    }
}

pub struct Day05;

impl Day for Day05 {
    type Input = Vec<Button>;
    type OP1 = usize;
    type OP2 = usize;

    fn parse_input(input: &str) -> Self::Input {
        input.split(' ').map(Button::parse).collect()
    }

    fn part_1(input: Self::Input) -> Self::OP1 {
        let mut nums = HashSet::<usize>::new();
        let mut space = vec![0usize];

        for _ in 0..3 {
            space = space
                .iter()
                .flat_map(|&n| input.iter().map(move |b| b.apply(n)))
                .filter(|&n| nums.insert(n))
                .collect();
        }

        nums.into_iter().sum()
    }

    fn part_2(input: Self::Input) -> Self::OP2 {
        let mut nums = HashSet::from([0usize]);
        let mut space = vec![0usize];

        while !space.is_empty() {
            space = space
                .iter()
                .flat_map(|&n| input.iter().filter_map(move |b| b.apply_capped(n)))
                .filter(|&n| nums.insert(n))
                .collect();
        }

        nums.into_iter().sum()
    }
}
