use aoc_2025::rotations;

fn main() {
    let mut position = 50;
    let mut count = 0;
    for rotation in rotations() {
        count += count0(position, rotation);
        position = (((position + rotation) % 100) + 100) % 100;
    }
    println!("Password is {count}");
}

fn count0(position: i32, rotation: i32) -> i32 {
    if rotation > 0 {
        (position + rotation).abs() / 100
    } else {
        let carry = if position != 0 && (position + (rotation % 100)) <= 0 {
            1
        } else {
            0
        };
        rotation.abs() / 100 + carry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count0_right() {
        assert_eq!(count0(90, 9), 0);
        assert_eq!(count0(90, 10), 1);
        assert_eq!(count0(90, 11), 1);
        assert_eq!(count0(90, 109), 1);
        assert_eq!(count0(90, 110), 2);
        assert_eq!(count0(90, 111), 2);
    }

    #[test]
    fn test_count0_left() {
        assert_eq!(count0(90, -89), 0);
        assert_eq!(count0(90, -90), 1);
        assert_eq!(count0(90, -91), 1);
        assert_eq!(count0(90, -189), 1);
        assert_eq!(count0(90, -190), 2);
        assert_eq!(count0(90, -191), 2);
    }

    #[test]
    fn test_count0_reference() {
        for p in 0..100 {
            for r in -1000..1000 {
                assert_eq!(count0(p, r), count0_reference(p, r));
            }
        }
    }

    fn count0_reference(pos: i32, v: i32) -> i32 {
        let inc = if v > 0 {
            1
        } else if v < 0 {
            -1
        } else {
            return 0;
        };
        let mut count = 0;
        let mut pos = pos;
        for _ in 0..v.abs() {
            pos = (((pos + inc) % 100) + 100) % 100;
            if pos == 0 {
                count += 1;
            }
        }
        count
    }
}
