use crate::prelude::*;
use glam::Vec2Swizzles;

pub fn part1(input: &str) -> Answer<u32> {
    let (_, connections) = parse(input)?;
    let mut graph: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for (a, connection) in connections {
        for b in connection {
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
    }
    let corner = *graph.iter().find(|c| c.1.len() == 2).unwrap().0;
    let mut top_row = vec![corner];
    loop {
        let edge = *graph
            .get(&top_row.last().unwrap())
            .unwrap()
            .iter()
            .find(|&e| !top_row.contains(e) && graph.get(e).unwrap().len() <= 3)
            .unwrap();
        top_row.push(edge);
        if graph.get(&edge).unwrap().len() == 2 {
            break;
        }
    }
    let size = top_row.len();
    let mid = size / 2;
    let mut grid = vec![top_row];
    while grid.len() < size {
        let last_row = grid.last().unwrap();
        let second_last_row = grid.get(grid.len().wrapping_sub(2));
        let mut new_row = Vec::with_capacity(size);
        for (i, v) in last_row.iter().enumerate() {
            let node = *graph[v]
                .iter()
                .find(|&a| {
                    new_row.last() != Some(a)
                        && last_row.get(i + 1) != Some(a)
                        && last_row.get(i.wrapping_sub(1)) != Some(a)
                        && second_last_row.map(|s| s.get(i)).flatten() != Some(a)
                })
                .unwrap();
            new_row.push(node);
            if i == mid && grid.len() == mid {
                return Ok(node);
            }
        }
        grid.push(new_row);
    }

    Ok(*grid.at((mid, mid)).unwrap())
}

pub fn part2(input: &str) -> Answer<String> {
    let (_, connections) = parse(input)?;
    let mut graph: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for (a, connection) in connections {
        for b in connection {
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
    }
    let corner = *graph.iter().find(|c| c.1.len() == 2).unwrap().0;
    let mut top_row = vec![corner];
    loop {
        let edge = *graph
            .get(&top_row.last().unwrap())
            .unwrap()
            .iter()
            .find(|&e| !top_row.contains(e) && graph.get(e).unwrap().len() <= 3)
            .unwrap();
        top_row.push(edge);
        if graph.get(&edge).unwrap().len() == 2 {
            break;
        }
    }
    let size = top_row.len();
    let mut grid = vec![top_row];
    while grid.len() < size {
        let last_row = grid.last().unwrap();
        let second_last_row = grid.get(grid.len().wrapping_sub(2));
        let mut new_row = Vec::with_capacity(size);
        for (i, v) in last_row.iter().enumerate() {
            let node = *graph[v]
                .iter()
                .find(|&a| {
                    new_row.last() != Some(a)
                        && last_row.get(i + 1) != Some(a)
                        && last_row.get(i.wrapping_sub(1)) != Some(a)
                        && second_last_row.map(|s| s.get(i)).flatten() != Some(a)
                })
                .unwrap();
            new_row.push(node);
        }
        grid.push(new_row);
    }

    let coord1 = coord(&grid, 1).unwrap();
    let coord2 = coord(&grid, 2).unwrap();
    let coord3 = coord(&grid, 3).unwrap();
    let coord2026 = coord(&grid, if cfg!(test) { 7 } else { 2026 }).unwrap();

    for i in 0..8 {
        let mut coord1 = coord1;
        let mut coord2 = coord2;
        let mut coord3 = coord3;
        let mut coord2026 = coord2026;
        let size = size as i32;
        if i & 1 == 0 {
            coord1 = coord1.with_x(size - coord1.x);
            coord2 = coord2.with_x(size - coord2.x);
            coord3 = coord3.with_x(size - coord3.x);
            coord2026 = coord2026.with_x(size - coord2026.x);
        }
        if i & 2 == 0 {
            coord1 = coord1.with_y(size - coord1.y);
            coord2 = coord2.with_y(size - coord2.y);
            coord3 = coord3.with_y(size - coord3.y);
            coord2026 = coord2026.with_y(size - coord2026.y);
        }
        if i & 4 == 0 {
            coord1 = coord1.yx();
            coord2 = coord2.yx();
            coord3 = coord3.yx();
            coord2026 = coord2026.yx();
        }
        let (c1, c2, c3) = (
            if cfg!(test) {
                IVec2::new(11, 20)
            } else {
                IVec2::new(47, 30)
            },
            if cfg!(test) {
                IVec2::new(10, 22)
            } else {
                IVec2::new(29, 59)
            },
            if cfg!(test) {
                IVec2::new(12, 20)
            } else {
                IVec2::new(56, 35)
            },
        );
        let offset = c1 - coord1;
        if coord2 + offset == c2 && coord3 + offset == c3 {
            let res = coord2026 + offset;
            return Ok(format!("{},{}", res.x, res.y));
        }
    }

    panic!("no solution found")
}

fn coord(grid: &Vec<Vec<u32>>, num: u32) -> Option<IVec2> {
    grid.iter().enumerate().find_map(|(i, r)| {
        r.iter()
            .enumerate()
            .find_map(|(j, &v)| (v == num).then_some(IVec2::new(i as i32, j as i32)))
    })
}

fn parse(input: &str) -> IResult<&str, Vec<(u32, Vec<u32>)>> {
    separated_list0(
        multispace0,
        separated_pair(
            complete::u32,
            tag("-"),
            separated_list1(tag(","), complete::u32),
        ),
    )
    .parse(input)
}
