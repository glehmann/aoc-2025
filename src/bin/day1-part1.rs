use aoc_2025::rotations;

fn main() {
    let mut position = 50;
    let mut count = 0;
    for rotation in rotations() {
        position = (((position + rotation) % 100) + 100) % 100;
        if position == 0 {
            count += 1;
        }
    }
    println!("Password is {count}");
}
