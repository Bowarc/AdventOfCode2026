const WAY: &str = "roygbv";

fn pos_of(s: char) -> usize {
    WAY.find(s).unwrap()
}

fn distance_of(current: char, s: char) -> usize {
    let r = ((WAY.len() + pos_of(s)) - pos_of(current)) % WAY.len();
    if r == 0 {
        return 6;
    }
    r
}

fn main() {
    let program = aoc::read_buffered_with_hint("day2")
        .unwrap()
        .chars()
        .filter(|c| WAY.contains(*c))
        .collect::<String>();

    // let program = "roygbv";

    let mut out = 0;

    let mut current = 'r';

    for i in program.chars() {
        out += distance_of(current, i);
        current = i;
    }

    println!("{out}");
}
