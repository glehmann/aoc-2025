use std::{
    fs::{File, read_to_string},
    io::{BufRead as _, BufReader},
};

pub fn rotations() -> impl Iterator<Item = i32> {
    BufReader::new(File::open("./input-day1.txt").unwrap())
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

pub fn product_ids() -> Vec<u64> {
    read_to_string("./input-day2.txt")
        .unwrap()
        .split(",")
        .flat_map(|range| {
            let (start, stop) = range.split_once("-").unwrap();
            let start: u64 = start.parse().unwrap();
            let stop: u64 = stop.trim().parse().unwrap();
            start..(stop + 1)
        })
        .collect()
}
