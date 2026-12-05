use std::collections::HashMap;
use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

pub fn day1() -> io::Result<()> {
    let file = File::open("data/day1.txt")?;
    let reader = BufReader::new(file);

    let mut num_to_count: HashMap<u32, usize> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let num: u32 = line.trim().parse().unwrap();

        *num_to_count.entry(num).or_insert(0) += 1;
    }

    let mut counts: Vec<(u32, usize)> = num_to_count.into_iter().collect();

    counts.sort_by_key(|a| a.1);

    let mut rarest_prod: u32 = 1;
    for (num, _) in counts.iter().take(3) {
        rarest_prod *= num;
    }

    counts.sort_by_key(|a| std::cmp::Reverse(a.1));
    let mut most_common_prod: u32 = 1;
    for (num, _) in counts.iter().take(3) {
        most_common_prod *= num;
    }

    println!("Product of most common nums: {most_common_prod}");
    println!("Product of rarest nums: {rarest_prod}");

    Ok(())
}

pub fn day2() {}

fn main() {
    let _ = day1();
}
