use itertools::Itertools;
use std::{
    collections::HashSet,
    io::{self, BufRead},
};
fn compute(fields: Vec<(i64, i64, i64)>, pair_count: usize) -> (usize, i64) {
    let pairs = fields.iter().tuple_combinations().sorted_by_key(|(x, y)| {
        (x.0 - y.0) * (x.0 - y.0) + (x.1 - y.1) * (x.1 - y.1) + (x.2 - y.2) * (x.2 - y.2)
    });
    let mut circuits: Vec<HashSet<(i64, i64, i64)>> = vec![];
    let mut modified = 0;
    let mut val1 = 0;
    let mut val2 = 0;
    for (x, y) in pairs {
        if modified == pair_count && val1 == 0 {
            val1 = circuits.iter().map(|c| c.len()).k_largest(3).product();
        }
        let circ_x = circuits.iter().position(|h| h.contains(x));
        let circ_y = circuits.iter().position(|h| h.contains(y));
        match (circ_x, circ_y) {
            (None, None) => {
                circuits.push(HashSet::from([*x, *y]));
                modified += 1;
            }
            (None, Some(posy)) => {
                circuits[posy].insert(*x);
                modified += 1;
            }
            (Some(posx), None) => {
                circuits[posx].insert(*y);
                modified += 1;
            }
            (Some(posx), Some(posy)) => {
                modified += 1;
                if posx != posy {
                    let c = circuits[posy].clone();
                    circuits[posx].extend(c);
                    circuits.remove(posy);
                }
            }
        }
        if circuits.len() == 1 && circuits[0].len() == fields.len() {
            val2 = x.0 * y.0;
            break;
        }
    }
    (val1, val2)
}

fn main() {
    let stdin = io::stdin();
    let parsed_lines = stdin.lock().lines().map(|x| x.expect("fucked up"));
    let field = parsed_lines
        .map(|x| {
            x.split(",")
                .map(|c| c.parse().expect("keine zahl"))
                .collect_tuple()
                .expect("kein tupel!!")
        })
        .collect();

    use std::time::Instant;
    let now = Instant::now();
    let (r1, r2) = compute(field, 1000);
    let elapsed = now.elapsed();
    println!("{} {}", r1, r2);

    println!("Elapsed: {:.2?}", elapsed);
}
