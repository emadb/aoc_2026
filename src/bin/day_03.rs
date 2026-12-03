use std::{collections::HashSet, vec};

use advent_of_code::utils::read_input;

const DAY: u8 = 3;

pub fn part_one(input: &str) -> u64 {

    let mut trees: Vec<char> = vec![];

    let max_r = input.lines().count();
    let mut max_c = 0;

    for line in input.lines() {
        max_c = line.chars().count();
        for ch in line.chars() {
            trees.push(ch);
        }

    }

    let mut count = 0;

    for r in 0..max_r {
        for c in 0..max_c {
            if trees[r * max_r + c] == '#' {
                count += find_squares(&trees, c, r, max_c, max_r);
            }
        }
    }

    count
}

fn find_squares(trees: &Vec<char>, x: usize, y: usize, max_c: usize, max_r: usize) -> u64 {
    let mut count = 0;
    let mut i = 1;

    while y+i < max_r && x+i < max_c {
        if trees[(y+i) * max_r + x+i] == '#' && trees[(y+i) * max_r + x] == '#' && trees[y* max_r + x+i] == '#'{
            count += 1;
        }
        i += 1;
    }
    count
}

pub fn part_two(input: &str) -> u64 {

    let mut trees: HashSet<(i32, i32)> = HashSet::new();
    let mut count = 0;
    for (c, line) in input.lines().enumerate() {
        for (r, ch) in line.chars().enumerate() {
            if ch == '#' { trees.insert((r as i32, c as i32)); }
        }
    }

    for &(x1, y1) in &trees {
        for &(x2, y2) in &trees {
            if (x1, y1) != (x2, y2) {
                let (dx, dy) = (x2 - x1, y2 - y1);
                if trees.contains(&(x1 - dy, y1 + dx)) && trees.contains(&(x2 - dy, y2 + dx)) {
                    count += 1;
                }
            }
        }
    }


    count / 4
}


fn main() {
    let input = read_input(DAY);
    println!("Part 1: {}", part_one(&input));
    println!("Part 2: {}", part_two(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: [&str;4] = [
"\
#...#
.....
.....
.....
#...#",
"\
.#..#
.....
.....
.#..#
.....
","\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#","\
#####
#####
#####
#####
#####"];

    #[test]
    fn part_one_example() {
        assert_eq!(part_one(EXAMPLE[0]), 1);
        assert_eq!(part_one(EXAMPLE[1]), 1);
        assert_eq!(part_one(EXAMPLE[2]), 2);
        assert_eq!(part_one(EXAMPLE[3]), 30);
    }

    #[test]
    fn part_two_example() {
        let e1 = "\
.#...
....#
.....
#....
...#.";
        assert_eq!(part_two(e1), 1);
    }

    #[test]
    fn part_one_real() {
        assert_eq!(part_one(&read_input(DAY)), 343);
    }

    #[test]
    fn part_two_real() {
        assert_eq!(part_two(&read_input(DAY)), 1413);
    }
}
