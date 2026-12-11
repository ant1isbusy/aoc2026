use super::Solution;

pub fn solve(input: &str) -> Solution {
    let mut grid: Vec<Vec<char>> = Vec::new();
    for l in input.lines() {
        let chars: Vec<_> = l.chars().collect();
        grid.push(chars);
    }
    let width = grid.len();

    let mut square_count = 0u32;
    for i in 0..width {
        for j in 0..width {
            if grid[i][j] != '#' {
                continue;
            }

            // potential start of square found
            // check each possible grid size
            for w in 1..(width - std::cmp::max(i, j)) {
                if let ('#', '#', '#') = (grid[i + w][j], grid[i][j + w], grid[i + w][j + w]) {
                    square_count += 1;
                }
            }
        }
    }
    (square_count, 1).into()
}
