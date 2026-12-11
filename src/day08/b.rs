use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::prelude::*;

pub fn get_dist(a: (i32, i32), b: (i32, i32)) -> (i32, i32) {
    (b.0 - a.0, b.1 - a.1)
}

pub fn get_sub(a: (i32, i32), b: (i32, i32)) -> (i32, i32) {
    (a.0 - b.0, a.1 - b.1)
}

pub fn get_add(a: (i32, i32), b: (i32, i32)) -> (i32, i32) {
    (a.0 + b.0, a.1 + b.1)
}

pub fn is_in_bounds((x, y): (i32, i32), (width, height): (i32, i32)) -> bool {
    x >= 0 && x < width && y >= 0 && y < height
}

pub fn run() -> Result<(), String> {
    let mut file = File::open("src/day08/input.txt").map_err(|e| e.to_string())?;
    let mut text = String::new();
    file.read_to_string(&mut text).map_err(|e| e.to_string())?;

    let grid: Vec<Vec<char>> = text.lines().map(|x| x.chars().collect()).collect();
    let height = grid.len() as i32;
    let width = grid[0].len() as i32;
    let mut antennas: Vec<(char, i32, i32)> = vec![];

    for (y, line) in grid.iter().enumerate() {
        for (x, chr) in line.iter().enumerate() {            
            if *chr != '.' {
                antennas.push((*chr, x as i32, y as i32));
            }
        }
    }

    let mut grouped: HashMap<char, Vec<(i32, i32)>> = HashMap::new();

    for (char, x, y) in antennas {
        if grouped.contains_key(&char) {
            grouped.get_mut(&char).unwrap().push((x, y));
        } else {
            grouped.insert(char, vec![(x, y)]);
        }
    }

    let mut total:HashSet<(i32, i32)>  = HashSet::new();

    for (_, coords) in grouped {
        let len = coords.len();
        let bounds = (width, height);

        for i in 0..len - 1 {
            for j in (i + 1)..len {
                let dist = get_dist(coords[i], coords[j]);
                let mut sub = get_sub(coords[i], dist);
                let mut add = get_add(coords[j], dist);
                
                while is_in_bounds(sub, bounds) {
                    total.insert(sub);
                    sub = get_sub(sub, dist);
                }

                while is_in_bounds(add, bounds) {
                    total.insert(add);
                    add = get_add(add, dist);
                }

                total.insert(coords[i]);
                total.insert(coords[j]);
            }
        }
    }

    println!("{}", total.len());

    Ok(())
}
