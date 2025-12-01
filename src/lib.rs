use std::{
    fs::File,
    io::{BufRead as _, BufReader},
};

pub fn rotations() -> impl Iterator<Item = i32> {
    BufReader::new(File::open("./input.txt").unwrap())
        .lines()
        .filter_map(|line| {
            let line = line.unwrap();
            if let Some(r) = line.chars().next() {
                let s: i32 = line[1..].parse().unwrap();
                Some(if r == 'L' { -s } else { s })
            } else {
                None
            }
        })
}
