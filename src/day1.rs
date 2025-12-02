use std::io::{self, BufRead};
use std::str::FromStr;
use std::collections::HashMap;


fn compute<A>(parsed: A) -> (i32, i32)
  where A: Iterator<Item = (i32, i32)> {
    /* day 1 */
    let mut pos: i32 = 50;
    let mut zero_crossings = 0;
    let mut total_jumps = 0;
    for (d,i) in parsed {
        let newpos = pos + d * i;
        let jumps = (pos.max(newpos) + 1000000000) / 100 - (pos.min(newpos) + 1000000000 - 1) / 100;
        pos = newpos;
        total_jumps += jumps;
        if pos % 100 == 0 {
            zero_crossings += 1;
            total_jumps -= 1;
        }
    }
    (zero_crossings, total_jumps)
}
fn main() {
    let stdin = io::stdin();
    let parsed = stdin.lock().lines().map(|a| { let a = a.expect("where's my line");
                                                let d = a.chars().next().map(|d| match d {
                                                    'L' => -1,
                                                    'R' => 1,
                                                    _ => panic!("wrong direction")
                                                }).expect("where's my direction");
                                                let n = a[1..].parse().expect("bunny integer");
                                                (d,n)});
    use std::time::Instant;
    let now = Instant::now();

    let (r1, r2) = compute(parsed);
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
        let data = vec![(-1,68),(-1,30),(1,48),(-1,5),(1,60),(-1,55),(-1,1),(-1,99),(1,14),(-1,82)];
        assert_eq!(compute(data.into_iter()), (3,0));
    }
}
