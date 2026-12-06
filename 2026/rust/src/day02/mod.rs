use crate::prelude::*;

pub fn part1(input: &str) -> Answer<i32> {
    let (_, program) = parse(input)?;
    let mut dist = 0;
    let mut location = 0;
    for waypoint in program {
        dist += (waypoint - location - 1).rem_euclid(6) + 1;
        location = waypoint
    }
    Ok(dist)
}

pub fn part2(input: &str) -> Answer<i32> {
    let (_, program) = parse(input)?;
    let mut idxes = [0; 6];
    for waypoint in program {
        idxes[waypoint as usize] += 1;
    }
    let mut dist = 0;
    let mut location = 0;
    for waypoint in chain!(
        repeat_n(0i32, idxes[0]),
        repeat_n(5, idxes[5]),
        repeat_n(4, idxes[4]),
        repeat_n(3, idxes[3]),
        repeat_n(2, idxes[2]),
        repeat_n(1, idxes[1]),
    ) {
        dist += (waypoint - location - 1).rem_euclid(6) + 1;
        location = waypoint
    }
    Ok(dist)
}

fn parse(input: &str) -> IResult<&str, Vec<i32>> {
    many1(complete::anychar.map_opt(|x| match x {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }))
    .parse(input)
}
