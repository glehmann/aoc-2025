use aoc_2025::rotations;

fn main() {
    let (_, count) = rotations().fold((50, 0), |(position, count), rotation| {
        let position = (((position + rotation) % 100) + 100) % 100;
        let count = count + (position == 0) as i32;
        (position, count)
    });
    println!("Password is {count}");
}
