use crate::prelude::*;

pub fn part1(input: &str) -> Answer<u64> {
    let (_, rooms) = parse(input)?;
    let (recursive_rooms, mundane_rooms) = rooms
        .into_iter()
        .map(|(c, (r, m))| ((c, r), (c, m)))
        .collect::<(HashMap<char, Vec<Vec<char>>>, HashMap<char, Vec<Vec<char>>>)>();

    let mut mundane_room_times: HashMap<(char, Direction, Direction), u64> = HashMap::new();
    for (&c, room) in mundane_rooms.iter() {
        let len = room.len() as i32;
        let middle = len / 2;
        for dir in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            let start = (dir.unit_vector() + IVec2::ONE) * middle;
            let mut new = HashSet::from([start]);
            let mut seen: HashSet<IVec2> = HashSet::new();
            let mut steps = 0;
            while !new.is_empty() {
                steps += 1;
                seen.extend(&new);
                let doing = new;
                new = HashSet::new();
                for pos in doing {
                    for neighbour in orthogonal_points(pos) {
                        if let Some('.') = room.at(neighbour).copied() {
                            if !seen.contains(&neighbour) {
                                new.insert(neighbour);
                                if neighbour.x == 0 {
                                    mundane_room_times.insert((c, dir, Direction::Left), steps);
                                }
                                if neighbour.x == len - 1 {
                                    mundane_room_times.insert((c, dir, Direction::Right), steps);
                                }
                                if neighbour.y == 0 {
                                    mundane_room_times.insert((c, dir, Direction::Up), steps);
                                }
                                if neighbour.y == len - 1 {
                                    mundane_room_times.insert((c, dir, Direction::Down), steps);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let mut room_times = mundane_room_times;
    for _ in 0..9 {
        let mut recursive_room_times: HashMap<(char, Direction, Direction), u64> = HashMap::new();
        for (&c, room) in recursive_rooms.iter() {
            let len = room.len() as i32;
            let middle = len / 2;
            let end_pos = [
                IVec2::new(middle, -1),
                IVec2::new(len, middle),
                IVec2::new(middle, len),
                IVec2::new(-1, middle),
            ];
            for start_dir in [
                Direction::Up,
                Direction::Right,
                Direction::Down,
                Direction::Left,
            ] {
                let start = (start_dir.unit_vector() + IVec2::ONE) * middle;
                let mut new = HashMap::from([(start, (0, start_dir))]);
                let mut seen: HashMap<IVec2, (u64, Direction)> = HashMap::new();
                while !new.is_empty() {
                    seen.extend(&new);
                    let doing = new;
                    new = HashMap::new();
                    for (pos, (cost, prev_dir)) in doing {
                        let here = *room.at(pos).unwrap();
                        for to_dir in [
                            Direction::Up,
                            Direction::Right,
                            Direction::Down,
                            Direction::Left,
                        ] {
                            let neighbour = pos + to_dir.unit_vector();
                            if !(room.at(neighbour).is_some() || end_pos.contains(&neighbour))
                                || seen.contains_key(&neighbour)
                            {
                                continue;
                            }
                            let Some(&extra_cost) = room_times.get(&(here, prev_dir, to_dir))
                            else {
                                continue;
                            };
                            let new_cost = cost + extra_cost + 1;
                            if neighbour == end_pos[to_dir as usize] {
                                recursive_room_times.insert((c, start_dir, to_dir), new_cost - 1);
                            } else {
                                new.entry(neighbour)
                                    .and_modify(|(c, d)| {
                                        if *c > new_cost {
                                            *c = new_cost;
                                            *d = to_dir.reverse();
                                        }
                                    })
                                    .or_insert((new_cost, to_dir.reverse()));
                            }
                        }
                    }
                }
            }
        }
        room_times = recursive_room_times;
    }

    Ok(*room_times
        .get(&('T', Direction::Left, Direction::Right))
        .unwrap())
}

fn parse(input: &str) -> IResult<&str, Vec<(char, (Vec<Vec<char>>, Vec<Vec<char>>))>> {
    separated_list0(
        multispace1,
        separated_pair(
            delimited(tag("Room \""), anychar, tag("\":")),
            multispace1,
            separated_pair(
                separated_list1(line_ending, many1(satisfy(|c: char| !c.is_whitespace()))),
                multispace1,
                separated_list1(line_ending, many1(satisfy(|c: char| !c.is_whitespace()))),
            ),
        ),
    )
    .parse(input)
}
