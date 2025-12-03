use std::cmp::Ordering;
use std::io::{self, BufRead};
use std::str::FromStr;

fn compute_one(input: &Vec<u32>) -> u32 {
    let input_but_last = &input[..input.len()-1];
    let (max_idx, max_val) = input_but_last.iter().enumerate().max_by(|f, g| if (f.1).cmp(g.1) == Ordering::Equal {g.0.cmp(&f.0)} else {f.1.cmp(g.1)}).expect("nonempty");
    let snd_max_val = input[max_idx+1..].iter().max().expect("another digit");
    //println!("{} {} {} ",max_val, snd_max_val, 10 * max_val + snd_max_val);
    10 * max_val + snd_max_val

}

fn compute_k(input: &Vec<u32>, k: usize) -> u64 {
    let mut start = 0;
    let mut res: u64 = 0;
    for i in (0..k).rev() {
    let input_but_last = &input[start..input.len()-i];
    let (max_idx, max_val) = input_but_last.iter().enumerate().max_by(|f, g| if (f.1).cmp(g.1) == Ordering::Equal {g.0.cmp(&f.0)} else {f.1.cmp(g.1)}).expect("nonempty");
    let max_idx = max_idx + start;
    start = max_idx+1;
    //println!("{} {} {} ",max_val, snd_max_val, 10 * max_val + snd_max_val);
    res *= 10;
    res += *max_val as u64;
        //println!("{:?} {} {} {}", input_but_last, i, start, res);
    }
    res
}

fn compute(input: Vec<Vec<u32>>) -> (u32,u64) {
    let res1 = input.iter().map(compute_one).sum();
    let res2 = input.iter().map(|x| compute_k(x,12)).sum();
    (res1,res2)
}

fn main() {
    let stdin = io::stdin();
    let parsed: Vec<Vec<u32>> = stdin
        .lock()
        .lines()
        .map(|x| x
             .expect("kaput")
             .chars()
             .map(|c| c.to_digit(10).expect("bro ist keine zahl"))
             .collect::<Vec<_>>())
        .collect();
    use std::time::Instant;
    let now = Instant::now();

    let (r1, r2) = compute(parsed);
    let elapsed = now.elapsed();
    println!("{} {}", r1, r2);

    println!("Elapsed: {:.2?}", elapsed);
}
