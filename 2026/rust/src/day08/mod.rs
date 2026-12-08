use crate::prelude::*;

pub fn part1(input: &str) -> Answer<String> {
    let (_, (seed, start, length)) = parse(input)?;
    let mut password = seed.bytes().collect_vec();
    for i in 0..  {
        if password.len() >= start + length {
            break;
        }
        password.extend_from_within(i..=i+i);
        let l = password.len();
        password[l - i - 1..].reverse();
    }
    let res = &password[start-1..start+length-1];
    Ok(String::from_utf8(res.to_vec())?)
}

pub fn part2(input: &str) -> Answer<String> {
    let (_, (seed, start, length)) = parse(input)?;
    let start = start + 100000000000000 - 1;
    let res = part2_rec(&seed.bytes().collect_vec(), start, length);
    Ok(String::from_utf8(res)?)
}

fn part2_rec(seed: &[u8], start: usize, length: usize) -> Vec<u8> {
    let end = start + length;
    if start < 300 {
        let mut password = seed.to_vec();
        for i in 0..  {
            if password.len() >= end {
                return password[start..end].to_vec();
            }
            password.extend_from_within(i..=i+i);
            let l = password.len();
            password[l - i - 1..].reverse();
        }
    }
    let seed_len = seed.len();
    let mut symlen = ((start as f64 * 2.0).sqrt()).floor() as usize;
    while step_calculation_range_start(seed_len, symlen) < start {
        symlen += 1;
    }
    let range_end = step_calculation_range_start(seed_len, symlen);
    if end <= range_end {
        let mut part = part2_rec(seed, symlen + range_end - end - 2, length);
        part.reverse();
        part
    } else {
        // if the password comes from 2 different operations we need to combine them etc
        // instead just increase the base case so this case hopefully doesn't occur
        todo!()
    }
}

fn step_calculation_range_start(seed_len: usize, step: usize) -> usize {
    seed_len + step * (step + 1) / 2 - step
}

fn parse(input: &str) -> IResult<&str, (&str, usize, usize)> {
    (
        delimited(tag("Seed: "), take_while1(|c: char| !c.is_whitespace()), multispace0),
        delimited(tag("Password start: "), complete::usize, multispace0),
        delimited(tag("Password length: "), complete::usize, multispace0),
    )
    .parse(input)
}
