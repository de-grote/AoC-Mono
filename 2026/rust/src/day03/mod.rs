use crate::prelude::*;

pub fn part1(input: &str) -> Answer<u32> {
    let (_, grid) = parse(input)?;
    let (w, l) = grid.size();
    let mut count = 0;

    for x in 0..w {
        for y in 0..l {
            let Some(true) = grid.at((x, y)) else {
                continue;
            };
            for dist in 1.. {
                let (Some(&c1), Some(&c2), Some(&c3)) = (
                    grid.at((x + dist, y)),
                    grid.at((x, y + dist)),
                    grid.at((x + dist, y + dist)),
                ) else {
                    break;
                };
                if c1 && c2 && c3 {
                    count += 1;
                }
            }
        }
    }
    Ok(count)
}

pub fn part2(input: &str) -> Answer<u32> {
    let (_, grid) = parse(input)?;
    let (w, l) = grid.size();
    let (w, l) = (w as i32, l as i32);
    let mut count = 0;

    for y in 0..l {
        for x in 0..w {
            let Some(true) = grid.at((x, y)) else {
                continue;
            };
            for dx in 1.. {
                if x + dx >= w {
                    break;
                }
                for dy in 0.. {
                    if y + dy >= l {
                        break;
                    }
                    if let (Some(true), Some(true), Some(true)) = (
                        grid.at((x + dx, y + dy)),
                        grid.at((x - dy, y + dx)),
                        grid.at((x + dx - dy, y + dx + dy)),
                    ) {
                        count += 1;
                    }
                }
            }
        }
    }
    Ok(count)
}

fn parse(input: &str) -> IResult<&str, Vec<Vec<bool>>> {
    separated_list0(
        line_ending,
        many1(anychar.map_opt(|c| match c {
            '.' => Some(false),
            '#' => Some(true),
            _ => None,
        })),
    )
    .parse(input)
}
