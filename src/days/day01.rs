use super::Solution;
use std::collections::HashMap;

pub fn solve(input: &str) -> Solution {
    let mut num_to_count: HashMap<u32, usize> = HashMap::new();

    for line in input.lines() {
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

    (most_common_prod, rarest_prod).into()
}
