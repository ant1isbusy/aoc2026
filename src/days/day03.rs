use super::Solution;

pub fn solve(input: &str) -> Solution {
    let mut vec: Vec<Vec<char>> = Vec::new();
    for l in input.lines() {
        let chars: Vec<_> = l.chars().collect();
        vec.push(chars);
    }

    for i in 0..vec.len() {
        for j in 0..vec[0].len() {
            println!("{i}, {j}");
        }
    }
    (1, 1).into()
}
