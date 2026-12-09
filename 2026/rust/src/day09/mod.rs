use crate::prelude::*;

pub fn part1(input: &str) -> Answer<u64> {
    let (_, mut grid) = parse(input)?;
    let (width, height) = grid.size();
    let mut changed = true;
    while changed {
        changed = false;
        for y in 0..height {
            for x in 0..width {
                if *grid.at((x, y)).unwrap() != '.' {
                    continue;
                }
                let left_forced = matches!(
                    grid.at((x.wrapping_sub(1), y)),
                    Some('-') | Some('L') | Some('F')
                );
                let right_forced = matches!(grid.at((x + 1, y)), Some('-') | Some('7') | Some('J'));
                let up_forced = matches!(
                    grid.at((x, y.wrapping_sub(1))),
                    Some('|') | Some('7') | Some('F')
                );
                let down_forced = matches!(grid.at((x, y + 1)), Some('|') | Some('L') | Some('J'));
                let c = match (left_forced, right_forced, up_forced, down_forced) {
                    (true, true, false, false) => '-',
                    (true, false, true, false) => 'J',
                    (true, false, false, true) => '7',
                    (false, true, true, false) => 'L',
                    (false, true, false, true) => 'F',
                    (false, false, true, true) => '|',
                    _ => {
                        let left_allowed = matches!(
                            grid.at((x.wrapping_sub(1), y)),
                            Some('-') | Some('L') | Some('F') | Some('.')
                        );
                        let right_allowed = matches!(
                            grid.at((x + 1, y)),
                            Some('-') | Some('7') | Some('J') | Some('.')
                        );
                        let up_allowed = matches!(
                            grid.at((x, y.wrapping_sub(1))),
                            Some('|') | Some('7') | Some('F') | Some('.')
                        );
                        let down_allowed = matches!(
                            grid.at((x, y + 1)),
                            Some('|') | Some('L') | Some('J') | Some('.')
                        );
                        match (left_allowed, right_allowed, up_allowed, down_allowed) {
                            (true, true, false, false) => '-',
                            (true, false, true, false) => 'J',
                            (true, false, false, true) => '7',
                            (false, true, true, false) => 'L',
                            (false, true, false, true) => 'F',
                            (false, false, true, true) => '|',
                            _ => continue,
                        }
                    }
                };
                *grid.at_mut((x, y)).unwrap() = c;
                changed = true;
            }
        }
    }
    let mut score = 0;
    for y in 0..height {
        for x in 0..width {
            let Some(&c) = grid.at((x, y)).filter(|&&c| c != '.') else {
                continue;
            };
            score += (1 + x * 1000 + y) as u64
                * match c {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => 0,
                }
        }
    }
    Ok(score)
}

pub fn part2(input: &str) -> Answer<u64> {
    let (_, mut grid) = parse(input)?;
    let (width, height) = grid.size();
    let mut components = grid
        .iter()
        .enumerate()
        .map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(|(x, _)| y * width + x)
                .collect_vec()
        })
        .collect_vec();
    let mut changed = true;
    while changed {
        changed = false;
        for y in 0..height {
            for x in 0..width {
                if let Some(&c) = grid.at((x, y)).filter(|&&c| c != '.') {
                    let (left, right, up, down) = match c {
                        '|' => (false, false, true, true),
                        '-' => (true, true, false, false),
                        'F' => (false, true, false, true),
                        '7' => (true, false, false, true),
                        'L' => (false, true, true, false),
                        'J' => (true, false, true, false),
                        _ => continue,
                    };
                    let comp = *components.at((x, y)).unwrap();
                    if left {
                        let other = *components.at((x - 1, y)).unwrap();
                        let (v, b) = if grid.at((x - 1, y)) == Some(&'.') {
                            (comp, false)
                        } else {
                            (comp.min(other), true)
                        };
                        if other != comp {
                            *components.at_mut((x, y)).unwrap() = v;
                            *components.at_mut((x - 1, y)).unwrap() = v;
                            changed |= b;
                        }
                    }
                    if right {
                        let other = *components.at((x + 1, y)).unwrap();
                        let (v, b) = if grid.at((x + 1, y)) == Some(&'.') {
                            (comp, false)
                        } else {
                            (comp.min(other), true)
                        };
                        if other != comp {
                            *components.at_mut((x, y)).unwrap() = v;
                            *components.at_mut((x + 1, y)).unwrap() = v;
                            changed |= b;
                        }
                    }
                    if up {
                        let other = *components.at((x, y - 1)).unwrap();
                        let (v, b) = if grid.at((x, y - 1)) == Some(&'.') {
                            (comp, false)
                        } else {
                            (comp.min(other), true)
                        };
                        if other != comp {
                            *components.at_mut((x, y)).unwrap() = v;
                            *components.at_mut((x, y - 1)).unwrap() = v;
                            changed |= b;
                        }
                    }
                    if down {
                        let other = *components.at((x, y + 1)).unwrap();
                        let (v, b) = if grid.at((x, y + 1)) == Some(&'.') {
                            (comp, false)
                        } else {
                            (comp.min(other), true)
                        };
                        if other != comp {
                            *components.at_mut((x, y)).unwrap() = v;
                            *components.at_mut((x, y + 1)).unwrap() = v;
                            changed |= b;
                        }
                    }
                    continue;
                }
                let left_forced = matches!(
                    grid.at((x.wrapping_sub(1), y)),
                    Some('-') | Some('L') | Some('F')
                );
                let right_forced = matches!(grid.at((x + 1, y)), Some('-') | Some('7') | Some('J'));
                let up_forced = matches!(
                    grid.at((x, y.wrapping_sub(1))),
                    Some('|') | Some('7') | Some('F')
                );
                let down_forced = matches!(grid.at((x, y + 1)), Some('|') | Some('L') | Some('J'));
                let left_comp = components.at((x.wrapping_sub(1), y));
                let right_comp = components.at((x + 1, y));
                let up_comp = components.at((x, y.wrapping_sub(1)));
                let down_comp = components.at((x, y + 1));
                let mut left_allowed = matches!(
                    grid.at((x.wrapping_sub(1), y)),
                    Some('-') | Some('L') | Some('F') | Some('.')
                );
                let mut right_allowed = matches!(
                    grid.at((x + 1, y)),
                    Some('-') | Some('7') | Some('J') | Some('.')
                );
                let mut up_allowed = matches!(
                    grid.at((x, y.wrapping_sub(1))),
                    Some('|') | Some('7') | Some('F') | Some('.')
                );
                let mut down_allowed = matches!(
                    grid.at((x, y + 1)),
                    Some('|') | Some('L') | Some('J') | Some('.')
                );
                if left_forced && left_comp == right_comp {
                    right_allowed = false;
                }
                if left_forced && left_comp == down_comp {
                    down_allowed = false;
                }
                if left_forced && left_comp == up_comp {
                    up_allowed = false;
                }
                if right_forced && right_comp == left_comp {
                    left_allowed = false;
                }
                if right_forced && right_comp == down_comp {
                    down_allowed = false;
                }
                if right_forced && right_comp == up_comp {
                    up_allowed = false;
                }
                if up_forced && up_comp == left_comp {
                    left_allowed = false;
                }
                if up_forced && up_comp == right_comp {
                    right_allowed = false;
                }
                if up_forced && up_comp == down_comp {
                    down_allowed = false;
                }
                if down_forced && down_comp == left_comp {
                    left_allowed = false;
                }
                if down_forced && down_comp == right_comp {
                    right_allowed = false;
                }
                if down_forced && down_comp == up_comp {
                    up_allowed = false;
                }
                let c = match (left_forced, right_forced, up_forced, down_forced) {
                    (true, true, false, false) => '-',
                    (true, false, true, false) => 'J',
                    (true, false, false, true) => '7',
                    (false, true, true, false) => 'L',
                    (false, true, false, true) => 'F',
                    (false, false, true, true) => '|',
                    _ => match (left_allowed, right_allowed, up_allowed, down_allowed) {
                        (true, true, false, false) => '-',
                        (true, false, true, false) => 'J',
                        (true, false, false, true) => '7',
                        (false, true, true, false) => 'L',
                        (false, true, false, true) => 'F',
                        (false, false, true, true) => '|',
                        _ => continue,
                    },
                };
                *grid.at_mut((x, y)).unwrap() = c;
                changed = true;
            }
        }
    }

    let mut score = 0;
    for y in 0..height {
        for x in 0..width {
            let Some(&c) = grid.at((x, y)).filter(|&&c| c != '.') else {
                continue;
            };
            score += (1 + x * 1000 + y) as u64
                * match c {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => 0,
                }
        }
    }
    Ok(score)
}

fn parse(input: &str) -> IResult<&str, Vec<Vec<char>>> {
    separated_list0(
        line_ending,
        many1(anychar.map_opt(|c: char| (!c.is_whitespace()).then_some(c))),
    )
    .parse(input)
}
