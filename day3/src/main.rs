fn main() {
    p1()
}

fn read_buffered_with_hint(path: &str) -> std::io::Result<String> {
    use std::fs::File;
    use std::io::{BufReader, Read as _};
    let file = File::open(path)?;
    let metadata = file.metadata()?;
    let size = usize::try_from(metadata.len()).map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "File is too large to fit in memory on this platform",
        )
    })?;

    let mut reader = BufReader::with_capacity(64 * 1024, file); // 64KB buffer
    let mut buffer = Vec::with_capacity(size); // Pre-allocate
    reader.read_to_end(&mut buffer)?;
    Ok(unsafe{String::from_utf8_unchecked(buffer)})
}
fn p1() {
    // let input = std::fs::read_to_string("input").unwrap();
    let input = read_buffered_with_hint("input").unwrap();
    let map = input
        .lines()
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    //     let input = "#####
    // #####
    // #####
    // #####
    // #####";

    let width = input.lines().next().unwrap().len();
    let height = input.lines().count();

    // (pt.y * self.size.x + pt.x) as u64

    let istree = |x: usize, y: usize| -> Option<bool> { Some(map.get(y)?.get(x)? == &'#') };

    let mut out = 0;

    let t1 = std::time::SystemTime::now();
    for x in 0..width {
        for y in 0..height {
            if istree(x, y).unwrap() {
                let mut i = 1;
                loop {
                    match istree(x + i, y + i) {
                        None => break,
                        Some(false) => {
                            i += 1;
                            continue;
                        }
                        Some(true) => {
                            if istree(x, y + i) == Some(true) && istree(x + i, y) == Some(true) {
                                // println!("Tree at  {x}, {y}, {}, {}", x + i, y + i);
                                out += 1
                            }
                            i += 1
                        }
                    }
                }
            }
        }
    }

    println!("{out}, {}", time::format(&t1.elapsed().unwrap(), -1));
}

fn p1_v2() {
    // let input = std::fs::read_to_string("input").unwrap();
    let input = read_buffered_with_hint("input").unwrap();
    //     let input = "#...#
    // .....
    // .....
    // .....
    // #...#";

    let t1 = std::time::SystemTime::now();
    let map = input
        .lines()
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    // (pt.y * self.size.x + pt.x) as u64

    let istree = |x: usize, y: usize| -> Option<bool> { Some(map.get(y)?.get(x)? == &'#') };

    let mut out = 0;
    let mut startx = Vec::new();

    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c != '#' {
                continue;
            }

            startx.push(x);
        }
        for (i, x) in startx.iter().enumerate() {
            for x2 in startx.iter().skip(i + 1) {
                let d = x2 - x;

                // println!(
                //     "Checking {x}, {x2} ({d}) {y}, {:?}, {:?}",
                //     istree(*x, y + d),
                //     istree(*x2, y + d)
                // );

                if istree(*x, y + d) == Some(true) && istree(*x2, y + d) == Some(true) {
                    // println!("Tree at {x}, {y}, {x2}, {y}");
                    out += 1;
                }
            }
        }
        startx.clear();
    }
    println!("{out}, {}", time::format(&t1.elapsed().unwrap(), -1));
}
