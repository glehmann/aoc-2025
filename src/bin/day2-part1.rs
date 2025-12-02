use aoc_2025::product_ids;

fn main() {
    let res: u64 = product_ids()
        .iter()
        .filter(|id| {
            let id = id.to_string();
            let (l, r) = id.split_at(id.len() / 2);
            l == r
        })
        .sum();
    println!("Password is {res}");
}
