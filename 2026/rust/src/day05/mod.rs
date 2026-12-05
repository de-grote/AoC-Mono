use crate::prelude::*;

pub fn part1(input: &str) -> Answer<u64> {
    let (_, buttons) = parse(input)?;
    let mut seen = HashSet::new();
    seen.insert(0);
    let mut new = HashSet::new();
    for _ in 0..3 {
        for &button in &buttons {
            for &num in seen.iter() {
                new.insert(match button {
                    Button::Append(i) => num * 10 + i,
                    Button::Mul(i) => num * i,
                    Button::Div(i) => num / i,
                    Button::Arrow(a, b) => num
                        .to_string()
                        .chars()
                        .map(|c| {
                            if c == char::from_digit(a as u32, 10).unwrap() {
                                char::from_digit(b as u32, 10).unwrap()
                            } else {
                                c
                            }
                        })
                        .collect::<String>()
                        .parse::<u64>()?,
                    Button::Oct => format!("{num:o}").parse::<u64>()?,
                    Button::Bksp => num / 10,
                });
            }
        }
        seen.extend(new);
        new = HashSet::new();
    }
    Ok(seen.into_iter().sum())
}

pub fn part2(input: &str) -> Answer<u64> {
    let (_, buttons) = parse(input)?;
    let mut seen = HashSet::new();
    seen.insert(0);
    let mut new = HashSet::new();
    loop {
        for &button in &buttons {
            for &num in seen.iter() {
                let new_num = match button {
                    Button::Append(i) => num * 10 + i,
                    Button::Mul(i) => num * i,
                    Button::Div(i) => num / i,
                    Button::Arrow(a, b) => num
                        .to_string()
                        .chars()
                        .map(|c| {
                            if c == char::from_digit(a as u32, 10).unwrap() {
                                char::from_digit(b as u32, 10).unwrap()
                            } else {
                                c
                            }
                        })
                        .collect::<String>()
                        .parse::<u64>()?,
                    Button::Oct => format!("{num:o}").parse::<u64>()?,
                    Button::Bksp => num / 10,
                };
                if new_num >= 10000 || seen.contains(&new_num) {
                    continue;
                }
                new.insert(new_num);
            }
        }
        if new.is_empty() {
            break;
        }
        seen.extend(new);
        new = HashSet::new();
    }
    Ok(seen.into_iter().sum())
}

#[derive(Clone, Copy, Debug)]
enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Arrow(u64, u64),
    Oct,
    Bksp,
}

fn parse(input: &str) -> IResult<&str, Vec<Button>> {
    separated_list0(
        multispace0,
        delimited(
            tag("["),
            alt((
                tag("bksp").map(|_| Button::Bksp),
                tag("oct").map(|_| Button::Oct),
                separated_pair(complete::u64, tag("->"), complete::u64)
                    .map(|(a, b)| Button::Arrow(a, b)),
                preceded(tag("*"), complete::u64).map(Button::Mul),
                preceded(tag("/"), complete::u64).map(Button::Div),
                complete::u64.map(Button::Append),
            )),
            tag("]"),
        ),
    )
    .parse(input)
}
