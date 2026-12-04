use advent_of_code::utils::read_input;

const DAY: u8 = 4;


fn find_short_seq(barcode: Vec<char>) -> usize {
    let len = barcode.len();

    for m in 1..=len {
        let mut temp: Vec<char> = Vec::with_capacity(len);
        temp.resize(len, '.');
        let mut found = true;

        for i in 0..len {
            let ch = barcode[i];
            if ch != '?' {
                let r = i % m;
                if temp[r] != '.' && temp[r] != ch {
                    found = false;
                    break;
                }
                temp[r] = ch;
            }
        }
        if found {return m};
    }
    len
}

pub fn part_one(input: &str) -> usize {

    let barcodes: Vec<Vec<char>> = input
        .lines().
        map(|l| l.chars().collect())
        .collect();

    let mut min = 0;

    for barcode in barcodes {
        min += find_short_seq(barcode);
    }

    min
}

pub fn part_two(input: &str) -> usize {
    let barcode: Vec<char> = input.replace("\n", "").chars().collect();
    find_short_seq(barcode)
}

fn main() {
    let input = read_input(DAY);
    println!("Part 1: {}", part_one(&input));
    println!("Part 2: {}", part_two(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

const EXAMPLE2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
    #[test]
    fn part_one_example() {
        assert_eq!(part_one(EXAMPLE1), 16);
    }

    #[test]
    fn part_one_real() {
        assert_eq!(part_one(&read_input(DAY)), 7990);
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two(EXAMPLE2), 16);
    }

    #[test]
    fn part_two_real() {
        assert_eq!(part_two(&read_input(DAY)), 0);
    }
}
