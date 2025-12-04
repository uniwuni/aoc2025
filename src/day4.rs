use std::cmp::Ordering;
use std::io::{self, BufRead};
use std::str::FromStr;

fn count_neighbors(input: &[Vec<bool>], x: usize, y: usize) -> usize {
    let mut count = 0;
    for (x2, y2) in [
        (x.wrapping_sub(1), y.wrapping_sub(1)),
        (x.wrapping_sub(1), y),
        (x.wrapping_sub(1), y + 1),
        (x, y.wrapping_sub(1)),
        (x, y + 1),
        (x + 1, y.wrapping_sub(1)),
        (x + 1, y),
        (x + 1, y + 1),
    ] {
        let val = input.get(y2).and_then(|c| c.get(x2));
        if val == Some(&true) {
            count += 1;
        }
    }
    count
}

fn compute(input: Vec<Vec<bool>>) -> (u32, u32) {
    let mut count_p_1 = 0;
    for y in 0..input.len() {
        for x in 0..input[0].len() {
            if input[y][x] && count_neighbors(&input, x, y) < 4 {
                count_p_1 += 1;
            }
        }
    }
    let mut count_p_2 = 0;
    let mut local_count = 1;
    let mut input = input;
    while local_count != 0 {
        local_count = 0;
        for y in 0..input.len() {
            for x in 0..input[0].len() {
                if input[y][x] && count_neighbors(&input, x, y) < 4 {
                    local_count += 1;
                    input[y][x] = false;
                }
            }
        }
        count_p_2 += local_count;
    }
    (count_p_1, count_p_2)
}

fn main() {
    let stdin = io::stdin();
    let parsed: Vec<Vec<bool>> = stdin
        .lock()
        .lines()
        .map(|x| {
            x.expect("kaput")
                .chars()
                .map(|c| c == '@')
                .collect::<Vec<_>>()
        })
        .collect();
    use std::time::Instant;
    let now = Instant::now();

    let (r1, r2) = compute(parsed);
    let elapsed = now.elapsed();
    println!("{} {}", r1, r2);

    println!("Elapsed: {:.2?}", elapsed);
}
