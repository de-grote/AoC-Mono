use crate::prelude::*;

pub fn part1(input: &str) -> Answer<String> {
    let (_, locations) = parse(input)?;
    let locations = locations.into_iter().collect::<HashMap<_, _>>();
    let mut cache = HashMap::new();
    let res = get_loc("SHOVEL", &locations, &mut cache);
    Ok(format!("{},{}", res.x, res.y))
}

fn get_loc<'a>(
    name: &'a str,
    locations: &'a HashMap<&'a str, Loc>,
    cache: &mut HashMap<&'a str, IVec2>,
) -> IVec2 {
    if let Some(&v) = cache.get(name) {
        return v;
    }
    let loc = *locations.get(name).unwrap();

    let res = match loc {
        Loc::At(ivec2) => ivec2,
        Loc::From(ivec2, x) => get_loc(x, locations, cache) + ivec2,
        Loc::Between(x, y) => (get_loc(x, locations, cache) + get_loc(y, locations, cache)) / 2,
    };

    cache.insert(name, res);

    res
}

#[cfg(not(feature = "z3"))]
pub fn part2(input: &str) -> Answer<String> {
    let _ = input;
    Ok("idk".into())
}

#[cfg(feature = "z3")]
pub fn part2(input: &str) -> Answer<String> {
    let (_, input) = parse(input)?;
    let names: HashSet<&str> = input
        .iter()
        .flat_map(|&(name, loc)| match loc {
            Loc::At(_) => vec![name],
            Loc::From(_, x) => vec![name, x],
            Loc::Between(x, y) => vec![name, x, y],
        })
        .collect();
    let mut locations: HashMap<&str, Vec<Loc>> = HashMap::new();
    for (name, l) in input {
        locations.entry(name).or_default().push(l);
    }

    let solver = z3::Solver::new();
    let mut var_map = HashMap::new();
    for name in names {
        let x = format!("{name}x");
        let y = format!("{name}y");
        let varx = z3::ast::Real::fresh_const(&x);
        let vary = z3::ast::Real::fresh_const(&y);
        var_map.insert(x, varx);
        var_map.insert(y, vary);
    }

    for (name, locs) in locations {
        let x = var_map.get(&format!("{name}x")).unwrap();
        let y = var_map.get(&format!("{name}y")).unwrap();
        for loc in locs {
            match loc {
                Loc::From(offset, v) => {
                    let vx = var_map.get(&format!("{v}x")).unwrap();
                    let vy = var_map.get(&format!("{v}y")).unwrap();
                    solver.assert(x.eq(vx + real(offset.x)));
                    solver.assert(y.eq(vy + real(offset.y)));
                }
                Loc::Between(a, b) => {
                    let ax = var_map.get(&format!("{a}x")).unwrap();
                    let ay = var_map.get(&format!("{a}y")).unwrap();
                    let bx = var_map.get(&format!("{b}x")).unwrap();
                    let by = var_map.get(&format!("{b}y")).unwrap();
                    solver.assert(x.eq((ax + bx) / real(2)));
                    solver.assert(y.eq((ay + by) / real(2)));
                }
                Loc::At(ivec2) => {
                    solver.assert(x.eq(real(ivec2.x)));
                    solver.assert(y.eq(real(ivec2.y)));
                }
            }
        }
    }
    let x = var_map.get("Xx").unwrap();
    let y = var_map.get("Xy").unwrap();

    let sol = solver.check_and_get_model([x, y], true).unwrap();
    Ok(format!(
        "{},{}",
        sol[0].to_string().trim_end_matches(".0"),
        sol[1].to_string().trim_end_matches(".0"),
    ))
}

#[cfg(feature = "z3")]
fn real(i: i32) -> z3::ast::Real {
    z3::ast::Int::from_i64(i as i64).to_real()
}

#[derive(Debug, Clone, Copy)]
enum Loc<'a> {
    At(IVec2),
    From(IVec2, &'a str),
    Between(&'a str, &'a str),
}

fn parse(input: &str) -> IResult<&str, Vec<(&str, Loc)>> {
    separated_list0(
        line_ending,
        separated_pair(
            take_while1(|c: char| !c.is_whitespace()),
            tag(" is "),
            alt((
                preceded(
                    tag("at "),
                    separated_pair(complete::i32, tag(","), complete::i32)
                        .map(|(x, y)| IVec2::new(x, y)),
                )
                .map(Loc::At),
                preceded(
                    tag("between "),
                    separated_pair(
                        take_while1(|c: char| !c.is_whitespace()),
                        tag(" and "),
                        take_while1(|c: char| !c.is_whitespace()),
                    ),
                )
                .map(|(a, b)| Loc::Between(a, b)),
                (
                    separated_pair(complete::i32, tag(","), complete::i32)
                        .map(|(x, y)| IVec2::new(x, y)),
                    preceded(tag(" from "), take_while1(|c: char| !c.is_whitespace())),
                )
                    .map(|(a, b)| Loc::From(a, b)),
            )),
        ),
    )
    .parse(input)
}
