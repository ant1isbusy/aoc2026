mod days;
use std::fs;

use crate::days::Solution;

pub fn parse_file(path: &str) -> String {
    fs::read_to_string(path).expect("Failed to read input file!")
}

pub fn print_sol(idx: u8, sol: &Solution) {
    println!("Solution for day {idx}:");
    println!("Part one: {}", sol.0);
    println!("Part two: {}", sol.1);
    println!("-----------------------------------------------------------------");
}

fn main() {
    let input1 = parse_file("data/day01.txt");
    let sol1 = days::day01::solve(&input1);
    print_sol(1, &sol1);

    let input2 = parse_file("data/day02.txt");
    let sol2 = days::day02::solve(&input2);
    print_sol(2, &sol2);

    let input3 = parse_file("data/day03.txt");
    let sol3 = days::day03::solve(&input3);
    print_sol(3, &sol3);
}
