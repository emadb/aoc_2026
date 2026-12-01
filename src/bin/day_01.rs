use std::collections::HashMap;

use advent_of_code::utils::read_input;

const DAY: u8 = 1;

fn build_frequency_list(input: &str) -> Vec<(u32, i32)> {
    let nums: Vec<u32> = input.split("\n").map(|c| {
        c.parse::<u32>().unwrap()
    }).collect();

    let mut freq: HashMap<u32, i32> = HashMap::new();

    for n in nums.iter() {
        match freq.get(n) {
            Some(f) => freq.insert(*n, f + 1),
            None => freq.insert(*n, 1)
        };
    }

    let vector: Vec<(u32, i32)> = freq.iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();

    vector
}

pub fn part_one(input: &str) -> u64 {
    let mut v = build_frequency_list(input);

    v.sort_by_key(|(_k, v)| { -1 * v });

    v.iter().take(3).fold(1, |acc, (k, _v)| {
        acc * (*k) as u64
    })
}

pub fn part_two(input: &str) -> u64 {
    let mut v = build_frequency_list(input);

    v.sort_by_key(|(_k, v)| { *v });

    v.iter().take(3).fold(1, |acc, (k, _v)| {
        acc * (*k) as u64
    })
}

fn main() {
    let input = read_input(DAY);
    println!("Part 1: {}", part_one(&input));
    println!("Part 2: {}", part_two(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part_one_example() {
        assert_eq!(part_one(EXAMPLE), 186276);
    }

    #[test]
    fn part_one_real() {
        assert_eq!(part_one(&read_input(DAY)), 136963232);
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two(EXAMPLE), 193050);
    }

    #[test]
    fn part_two_real() {
        assert_eq!(part_two(&read_input(DAY)), 482478000);
    }
}
