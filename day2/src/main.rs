fn main() {
    p2()
}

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

fn p1() {
    let program = std::fs::read_to_string("input")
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

fn p2() {
    let program = std::fs::read_to_string("input")
        .unwrap()
        .chars()
        .filter(|c| WAY.contains(*c))
        .collect::<String>();

    // let program = "rybryb";

    let mut counts = std::collections::HashMap::with_capacity(WAY.len());

    for i in program.chars() {
        counts.entry(i).and_modify(|n| *n += 1).or_insert_with(|| 0);
    }

    let uniques = std::collections::HashSet::<_>::from_iter(program.chars());

    let mut current = 'r';

    let mut out = 0;

    for _ in 0..(uniques.len()) {
        let furthest = {
            let mut l = WAY
                .chars()
                .filter(|c| counts.contains_key(c))
                .collect::<Vec<char>>();
            l.sort_unstable_by_key(|c| distance_of(current, *c));
            println!("{l:?}");

            *l.last().unwrap()
        };

        out += distance_of(current, furthest);

        out += counts.get(&furthest).unwrap() * 6;
        counts.remove(&furthest);

        current = furthest;
    }

    println!("{out}")
}
