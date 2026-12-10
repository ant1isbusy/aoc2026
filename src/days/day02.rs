use super::Solution;

pub fn solve(input: &str) -> Solution {
    let v = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut traveled = 0;
    let mut idx = 0;
    for letter in input.trim().chars() {
        let Some(target_idx) = v.iter().position(|&c| c == letter) else {
            break;
        };

        let steps = match (target_idx + 6 - idx) % 6 {
            0 => 6,
            s => s,
        };
        idx = target_idx;
        traveled += steps;
    }
    (traveled, 0).into()
}
