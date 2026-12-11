use crate::prelude::*;

pub fn part1(input: &str) -> Answer<i64> {
    let (_, instr) = parse(input)?;
    let mut acc = 2026;
    for (inst, cond) in instr {
        if let Some(cond) = cond {
            let b = match cond {
                Cond::Lt(i) => acc < i,
                Cond::Gt(i) => acc > i,
            };
            if !b {
                continue;
            }
        }
        acc = match inst {
            Instr::Add(i) => acc + i,
            Instr::Sub(i) => i - acc,
        }
    }
    Ok(acc)
}

pub fn part2(input: &str) -> Answer<i64> {
    let (_, instr) = parse(input)?;
    let mut accs: Vec<(i64, i64)> = vec![(2026, 2026)];
    for (inst, cond) in instr.into_iter().rev() {
        let mut new = Vec::new();
        for (lo, hi) in accs {
            let (old_lo, old_hi) = match inst {
                Instr::Add(i) => (lo - i, hi - i),
                Instr::Sub(i) => (i - hi, i - lo),
            };
            if let Some(cond) = cond {
                let (lt, i) = match cond {
                    Cond::Lt(i) => (true, i),
                    Cond::Gt(i) => (false, i),
                };
                if (lt && old_hi < i) || (!lt && old_lo > i) {
                    new.push((old_lo, old_hi));
                } else if lt && old_lo < i  {
                    new.push((old_lo, i - 1));
                } else if !lt && old_hi > i {
                    new.push((i + 1, old_hi));
                }
                if (lt && lo >= i) || (!lt && hi <= i) {
                    new.push((lo, hi));
                } else if lt && hi >= i  {
                    new.push((i, hi));
                } else if !lt && lo <= i {
                    new.push((lo, i));
                }
            } else {
                new.push((old_lo, old_hi));
            }
        }
        new.sort();
        accs = Vec::new();
        let mut merging: Option<(i64, i64)> = None;
        for (lo, hi) in new {
            if let Some((old_lo, old_hi)) = merging {
                if lo <= old_hi + 1 {
                    merging = Some((old_lo, old_hi.max(hi)));
                } else {
                    accs.push((old_lo, old_hi));
                    merging = Some((lo, hi));
                }
            } else {
                merging = Some((lo, hi));
            }
        }
        if let Some(merge) = merging {
            accs.push(merge);
        }
    }
    Ok(accs.into_iter().map(|(lo, hi)| hi - lo + 1).sum())
}

#[derive(Debug, Clone, Copy)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

#[derive(Debug, Clone, Copy)]
enum Instr {
    Add(i64),
    Sub(i64),
}

fn parse(input: &str) -> IResult<&str, Vec<(Instr, Option<Cond>)>> {
    separated_list0(
        line_ending,
        preceded(
            tag("acc = "),
            separated_pair(
                alt((
                    preceded(tag("acc + "), complete::i64).map(Instr::Add),
                    terminated(complete::i64, tag(" - acc")).map(Instr::Sub),
                )),
                space0,
                opt(preceded(
                    tag("if acc "),
                    alt((
                        preceded(tag("< "), complete::i64).map(Cond::Lt),
                        preceded(tag("> "), complete::i64).map(Cond::Gt),
                    )),
                )),
            ),
        ),
    )
    .parse(input)
}
