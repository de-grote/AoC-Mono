use crate::prelude::*;

pub fn part1(input: &str) -> Answer<usize> {
    let (_, seqs) = parse(input)?;
    let mut count = 0;
    for seq in seqs {
        for c in 1.. {
            let groups = seq
                .iter()
                .enumerate()
                .map(|(i, v)| (i % c, v))
                .into_group_map();
            let b = groups
                .values()
                .all(|v| v.iter().copied().flatten().all_equal());
            if b {
                count += c;
                break;
            }
        }
    }
    Ok(count)
}

pub fn part2(input: &str) -> Answer<usize> {
    let (_, seqs) = parse(input)?;
    let seq = seqs.into_iter().flatten().collect_vec();
    for c in 1.. {
        let groups = seq
            .iter()
            .enumerate()
            .map(|(i, v)| (i % c, v))
            .into_group_map();
        let b = groups
            .values()
            .all(|v| v.iter().copied().flatten().all_equal());
        if b {
            return Ok(c);
        }
    }
    panic!()
}

fn parse(input: &str) -> IResult<&str, Vec<Vec<Option<u32>>>> {
    separated_list0(
        line_ending,
        many1(anychar.map_opt(|x| match x {
            'r' => Some(Some(0)),
            'o' => Some(Some(1)),
            'y' => Some(Some(2)),
            'g' => Some(Some(3)),
            'b' => Some(Some(4)),
            'v' => Some(Some(5)),
            '?' => Some(None),
            _ => None,
        })),
    )
    .parse(input)
}
