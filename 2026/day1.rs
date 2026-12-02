use std::{
    fs::File,
    io::{BufRead, BufReader},
    collections::HashMap
};

fn main() {
    let reader = BufReader::new(
        File::open("input.txt").expect("could not open input.txt"),
    );

    let mut counts: HashMap<i32, i32> = HashMap::new();

    for line in reader.lines() {
        let number: i32 = line
            .expect("could not read line")
            .trim()
            .parse()
            .expect("line is not a valid integer");

        *counts.entry(number).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i32, i32)> = counts.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));

    println!("Part 1: {}", pairs[0].0 * pairs[1].0 * pairs[2].0);
    println!("Part 2: {}", pairs[pairs.len() - 1].0 * pairs[pairs.len() - 2].0 * pairs[pairs.len() - 3].0);
}