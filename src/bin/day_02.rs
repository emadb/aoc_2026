use std::{collections::HashMap, time::Instant};
use advent_of_code::utils::read_input;

const DAY: u8 = 2;

pub fn part_one(input: &str) -> u64 {
    let distances: HashMap<char, usize> = [('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)].iter().cloned().collect();

    let instructions: Vec<char> = input.chars().collect();

    let mut travel = 0;
    let mut current_index = 0;

    for c in instructions {
        let index = distances.get(&c).unwrap();
        if current_index >= *index {
            travel += (index + 6) - current_index;
        } else {
            travel += index - current_index;
        }
        current_index = *index;
    }
    travel as u64
}


pub fn part_two(input: &str) -> u64 {
    let distances: HashMap<char, usize> = [('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)].iter().cloned().collect();


    let mut instructions: Vec<char> = input.chars().collect();
    instructions.sort_by_key(|c| (distances[c] * 5) % 6);

    let mut travel = 0;
    let mut current_index = 0;

    for c in instructions {
        let index = distances.get(&c).unwrap();
        if current_index >= *index {
            travel += (index + 6) - current_index;
        } else {
            travel += index - current_index;
        }
        current_index = *index;
    }
    travel as u64
}

fn main() {
    let input = read_input(DAY);
    let i = Instant::now();
    println!("Part 1: {}", part_one(&input));
    println!("{:?}", i.elapsed());
    println!("Part 2: {}", part_two(&input));
    println!("{:?}", i.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        assert_eq!(part_one("obbvb"), 16);
        assert_eq!(part_one("roygbv"), 11);
        assert_eq!(part_one("vbgyor"), 30);
        assert_eq!(part_one("vvvvvv"), 35);

    }


    #[test]
    fn part_one_real() {
        assert_eq!(part_one(&read_input(DAY)), 3568);
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two("rybryb"), 32);
        assert_eq!(part_two("rvvvbg"), 33);
        assert_eq!(part_two("groovyyoyo"), 55);
        assert_eq!(part_two("roygbvroygbvroygbv"), 103);
    }
    #[test]
    fn part_two_real() {
        assert_eq!(part_two(&read_input(DAY)), 5845);
    }
}
