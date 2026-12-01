use crate::prelude::*;

pub fn part1(input: &str) -> Answer<u32> {
    let (_, r) = parse(input)?;
    let mut map: HashMap<u32, i32> = HashMap::new();
    for i in r {
        *map.entry(i).or_default() += 1;
    }
    let res = map
        .into_iter()
        .sorted_by_key(|(_, b)| -*b)
        .map(|(a, _)| a)
        .take(3)
        .product();
    Ok(res)
}

pub fn part2(input: &str) -> Answer<u32> {
    let (_, r) = parse(input)?;
    let mut map: HashMap<u32, i32> = HashMap::new();
    for i in r {
        *map.entry(i).or_default() += 1;
    }
    let res = map
        .into_iter()
        .sorted_by_key(|(_, b)| *b)
        .map(|(a, _)| a)
        .take(3)
        .product();
    Ok(res)
}

fn parse(input: &str) -> IResult<&str, Vec<u32>> {
    separated_list0(line_ending, complete::u32).parse(input)
}
