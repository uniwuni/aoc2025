use std::io::{self, BufRead};
fn compute(exprs: Vec<(String, Vec<u64>)>) -> (u64, u64) {
    let total = exprs
        .iter()
        .map(|(op, v)| {
            if op == "*" {
                v.iter().product::<u64>()
            } else {
                v.iter().sum()
            }
        })
        .sum();
    (total, 0)
}
fn transpose<A>(v: Vec<Vec<A>>) -> Vec<Vec<A>>
where
    A: Clone,
{
    (0..v[0].len())
        .map(|i| v.iter().map(move |w| w[i].clone()).collect::<Vec<_>>())
        .collect()
}
fn main() {
    let stdin = io::stdin();
    let parsed_lines = stdin.lock().lines();
    let step1 = parsed_lines
        .map(|x| x.expect("fucked up"))
        .collect::<Vec<_>>();
    let step2 = step1
        .clone()
        .into_iter()
        .map(|s| {
            s.split_ascii_whitespace()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let transposed = transpose(step2)
        .iter()
        .map(|v| {
            (
                v[v.len() - 1].clone(),
                v[..v.len() - 1]
                    .iter()
                    .map(|s| s.parse::<u64>().expect("bah"))
                    .collect::<Vec<_>>(),
            )
                .clone()
        })
        .collect::<Vec<_>>();
    // part 2
    let operators = step1[step1.len() - 1].clone();
    let numbers = transpose(
        step1[..step1.len() - 1]
            .iter()
            .map(|x| x.chars().collect::<Vec<_>>())
            .collect(),
    )
    .into_iter()
    .map(|c| c.into_iter().collect::<String>().trim().parse::<u64>());
    //println!("{:?} {:?}",operators,numbers);
    let mut operator = 'ä';
    let mut accum = 0;
    let mut total = 0;
    for (c, num) in operators.chars().zip(numbers) {
        if c == '*' || c == '+' {
            operator = c;
            total += accum;
            if c == '*' {
                accum = 1;
            } else {
                accum = 0;
            }
        }
        //println!("{num:?}, {accum}, {operator}");

        if operator == '*' {
            accum *= num.unwrap_or(1);
        } else {
            accum += num.unwrap_or(0);
        }
    }
    total += accum;

    use std::time::Instant;
    let now = Instant::now();
    let (r1, r2) = compute(transposed);
    let elapsed = now.elapsed();
    println!("{} {}", r1, total);

    println!("Elapsed: {:.2?}", elapsed);
}
