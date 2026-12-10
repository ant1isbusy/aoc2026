use super::Solution;

fn dist(from: usize, to: usize) -> u8 {
    if from == to {
        6
    } else {
        ((to + 6 - from) % 6) as u8
    }
}

pub fn solve(input: &str) -> Solution {
    let v = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut traveled = 0;
    let mut idx = 0;
    let mut counts = [0u32; 6];
    for letter in input.trim().chars() {
        let Some(target_idx) = v.iter().position(|&c| c == letter) else {
            break;
        };
        counts[target_idx] += 1;

        let steps = match (target_idx + 6 - idx) % 6 {
            0 => 6,
            s => s,
        };
        idx = target_idx;
        traveled += steps;
    }

    // part 2 -> picking always furthestmost movement
    let mut traveled_p2 = 0u32;
    let mut curr = 0;
    for _ in 0..input.trim().chars().count() {
        let best_idx = (0..6)
            .filter(|&c| counts[c] > 0)
            .max_by_key(|&c| dist(curr, c))
            .unwrap();
        let steps = dist(curr, best_idx);
        curr = best_idx;
        counts[best_idx] -= 1;
        traveled_p2 += steps as u32;
    }

    (traveled, traveled_p2).into()
}
