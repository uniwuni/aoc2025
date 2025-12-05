use std::io::{self, BufRead};

fn simplify(input: Vec<(u64,u64)>) -> Vec<(u64,u64)> {
    let mut input = input;
    input.sort();
        let mut i = 0;
        while i < input.len() - 1 {
            if input[i+1].0 <= input[i].1 {
                input[i].1 = input[i].1.max(input[i+1].1);
                input.remove(i+1);
            } else {
                i += 1;
            }
        }
    input
}

fn compute(ranges: Vec<(u64, u64)>, numbers: Vec<u64>) -> (u64, u64) {
    let ranges = simplify(ranges);
    let mut count = 0;
    for n in numbers {
        let res = &ranges.binary_search_by_key(&n, |&a| a.0);
        match res {
            Ok(_) => count += 1,
            Err(index) => {
                if *index > 0 {
                    let (lower, higher) = ranges[index-1];
                    if lower <= n && n <= higher {
                        //println!("{}",n);
                        count += 1;
                    }
                }},
        }
    }
    let count2 = ranges.iter().map(|(x,y)| y-x + 1).sum();
    //println!("{:?}",ranges);
    (count,count2)
}

fn main() {
    let stdin = io::stdin();
    let mut parsed_lines = stdin
        .lock()
        .lines()
        .map(|x| x.expect("fucked up"));
    let early = parsed_lines.by_ref().take_while(|x| x != "")
                                     .map(|x| {
                                         let Some((a,b)) = x.split_once('-') else {
                                             panic!("input evil");
                                         };
                                         (a.parse::<u64>().expect("number!!"), b.parse::<u64>().expect("number!!"))})
                                     .collect::<Vec<_>>();
    let late = parsed_lines.map(|a| a.parse::<u64>().expect("number!")).collect::<Vec<_>>();

    use std::time::Instant;
    let now = Instant::now();
    let (r1, r2) = compute(early, late);
    let elapsed = now.elapsed();
    println!("{} {}", r1, r2);

    println!("Elapsed: {:.2?}", elapsed);
}
