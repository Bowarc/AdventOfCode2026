use std::io::Read;

pub fn run() {
    let mut input = std::fs::OpenOptions::new().read(true).open("input").unwrap();

    let mut input_str= String::new();
    let _bytes_read= input.read_to_string(&mut input_str);
    
    let mut counters = std::collections::HashMap::new();

    for i in input_str.lines().map(|s|s.parse::<i32>().unwrap()) {
        counters
            .entry(i)
            .and_modify(|n| *n += 1)
            .or_insert_with(|| 0);
    }

    println!("{counters:?}");


    let mut out = 1;

    for i in 0..3 {
        // P1, P2, is max_by and min_by
        let (bk, bv) = counters.iter().min_by(|(_k1, v1), (_k2, v2)| v1.cmp(v2)).unwrap();
        let (bk, bv) = (*bk, *bv);
        counters.remove(&bk).unwrap();
        println!("best: {bk}");
        out *= bk;
    }
    println!("{out}");
}

