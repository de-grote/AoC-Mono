use crate::prelude::*;

pub fn part1(input: &str) -> Answer<u64> {
    let (_, grids) = parse(input)?;
    let mut res = 1;
    for grid in grids {
        let mut grid_res = 0;
        for (idx, &start) in grid[1].iter().enumerate() {
            if start != '@' {
                continue;
            }
            let mut new = HashSet::from([IVec2::new(idx as i32, 1)]);
            let mut seen: HashSet<IVec2> = HashSet::new();
            let mut steps = 0;
            'outer: loop {
                steps += 1;
                seen.extend(&new);
                let doing = new;
                new = HashSet::new();
                for pos in doing {
                    for neighbour in orthogonal_points(pos) {
                        match grid.at(neighbour).copied() {
                            Some('#') | None => continue,
                            Some('S') => break 'outer,
                            _ => {
                                if !seen.contains(&neighbour) {
                                    new.insert(neighbour);
                                }
                            }
                        }
                    }
                }
            }
            grid_res += steps;
        }
        res *= grid_res;
    }
    Ok(res)
}

pub fn part2(input: &str) -> Answer<u64> {
    let (_, grids) = parse(input)?;
    let mut res = 1;
    for grid in grids {
        let start = grid[1]
            .iter()
            .enumerate()
            .filter_map(|(x, &c)| (c == '@').then_some(IVec2::new(x as i32, 1)))
            .collect_vec();
        let end = grid[grid.len() - 2]
            .iter()
            .enumerate()
            .filter_map(|(x, &c)| (c == 'S').then_some(IVec2::new(x as i32, grid.len() as i32 - 2)))
            .collect_vec();
        let mut new: HashSet<Vec<IVec2>> = HashSet::from([start]);
        let mut seen: HashSet<Vec<IVec2>> = HashSet::new();
        let mut steps = 0;
        'outer: loop {
            steps += 1;
            seen.extend(new.iter().cloned());
            let doing = new;
            new = HashSet::new();
            for poss in doing {
                for dir in orthogonal_points(IVec2::ZERO) {
                    let next = poss
                        .iter()
                        .map(|&pos| match grid.at(pos + dir).copied() {
                            Some('#') | None => pos,
                            _ => pos + dir,
                        })
                        .collect_vec();
                    if next == end {
                        break 'outer;
                    }
                    if !seen.contains(&next) {
                        new.insert(next);
                    }
                }
            }
        }
        res *= steps;
    }
    Ok(res)
}

fn parse(input: &str) -> IResult<&str, Vec<Vec<Vec<char>>>> {
    separated_list0(
        multispace1,
        separated_list1(line_ending, many1(satisfy(|c: char| !c.is_whitespace()))),
    )
    .parse(input)
}
