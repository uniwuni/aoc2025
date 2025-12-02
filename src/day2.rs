use ilog::IntLog;
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead};
use std::str::FromStr;

fn replicate_int(num: i64, base: usize) -> Option<i64> {
    let b = (10 as i64).pow(num.log10() as u32 + 1);
    let mut prod = 0;
    for i in 0..base {
        prod += b.pow(i as u32);
    }
    num.checked_mul(prod)
}

fn compute(mins: Vec<i64>, maxs: Vec<i64>) -> (i64, i64) {
    /* day 1 */
    let max_max_log = maxs.iter().max().expect("nonempty").log10();
    let mut list: HashSet<i64> = HashSet::new();
    let mut summed = 0;
    for deg in [2, 3, 5, 7] {
        let max_value_checked: usize = 10_usize.pow((1 + max_max_log / deg) as u32);
        for i in 1..=max_value_checked {
            let to_check = replicate_int(i as i64, deg);
            if let Some(to_check) = to_check {
                for k in 0..maxs.len() {
                    if mins[k] <= to_check && to_check <= maxs[k] {
               //         println!("{}", to_check);
                        list.insert(to_check);
                        if deg == 2 {
                            summed += to_check;
                        }
                        break;
                    }
                }
            }
        }
    }

    (summed, list.iter().sum())
}
fn main() {
    let stdin = io::stdin();
    let parsed: (_, _) = stdin
        .lock()
        .lines()
        .next()
        .expect("no input")
        .expect("hop")
        .split(",")
        .map(|a| {
            let mut i = a.splitn(2, |x| x == '-');

            (
                i.next().expect("one thing").parse::<i64>().expect("number"),
                i.next()
                    .expect("the other thing")
                    .parse::<i64>()
                    .expect("number"),
            )
        })
        .unzip();

    use std::time::Instant;
    let now = Instant::now();

    let (r1, r2) = compute(parsed.0, parsed.1);
    let elapsed = now.elapsed();
    println!("{} {}", r1, r2);

    println!("Elapsed: {:.2?}", elapsed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        // avoid parsing issues
        let data = vec![
            (-1, 68),
            (-1, 30),
            (1, 48),
            (-1, 5),
            (1, 60),
            (-1, 55),
            (-1, 1),
            (-1, 99),
            (1, 14),
            (-1, 82),
        ];
    }
}
