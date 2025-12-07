use std::io::{self, BufRead};


#[derive(PartialEq,Eq,Debug,Clone,Copy)]
enum Field { Empty, Splitter, Start }

fn compute(fields: Vec<Vec<Field>>) -> (u64, u64) {
   let mut counter = 0;
   let mut buns: Vec<u64> = vec![0; fields[0].len()];
   for row in fields {
       let mut newbuns = buns.clone();
       for (i,field) in row.iter().enumerate() {
           match field {
            Field::Empty => (),
            Field::Splitter => {
                newbuns[i-1] += buns[i];
                newbuns[i] = 0;
                newbuns[i+1] += buns[i];
                if buns[i] != 0 {
                  counter += 1;
                }
            }
               Field::Start => { newbuns[i] = 1;}
           }
       }
       buns = newbuns;
   }
  (counter,buns.iter().sum())
}

fn main() {
    let stdin = io::stdin();
    let parsed_lines = stdin
        .lock()
        .lines()
        .map(|x| x.expect("fucked up"));
    let field = parsed_lines.map(|x| x.chars().map(|c| match c {
        '.' => Field::Empty,
        '^' => Field::Splitter,
        'S' => Field::Start,
        _ => panic!("sick and twisted")
    } ).collect()).collect();

    use std::time::Instant;
    let now = Instant::now();
    let (r1, r2) = compute(field);
    let elapsed = now.elapsed();
    println!("{} {}", r1, r2);

    println!("Elapsed: {:.2?}", elapsed);
}
