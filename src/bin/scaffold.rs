use std::env;
use std::fs;
use std::path::Path;
use std::process;

const TEMPLATE: &str = r#"use advent_of_code::utils::read_input;

const DAY: u8 = {DAY};

pub fn part_one(_input: &str) -> u64 {
    todo!()
}

pub fn part_two(_input: &str) -> u64 {
    todo!()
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
";

    #[test]
    fn part_one_example() {
        assert_eq!(part_one(EXAMPLE), 0);
    }

    #[test]
    fn part_two_example() {
        assert_eq!(part_two(EXAMPLE), 0);
    }

    #[test]
    fn part_one_real() {
        assert_eq!(part_one(&read_input(DAY)), 0);
    }

    #[test]
    fn part_two_real() {
        assert_eq!(part_two(&read_input(DAY)), 0);
    }
}
"#;

fn parse_day(argument: Option<String>) -> Result<u8, String> {
    let argument = argument.ok_or("usage: cargo scaffold <day>")?;
    match argument.parse::<u8>() {
        Ok(day) if (1..=25).contains(&day) => Ok(day),
        _ => Err(format!(
            "invalid day '{argument}': expected a number between 1 and 25"
        )),
    }
}

fn scaffold(day: u8) -> Result<String, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/bin")
        .join(format!("day_{day:02}.rs"));

    if path.exists() {
        return Err(format!(
            "{} already exists, not overwriting",
            path.display()
        ));
    }

    let content = TEMPLATE.replace("{DAY}", &day.to_string());
    fs::write(&path, content)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    Ok(format!(
        "created {}\nnext: save your input as inputs/day_{day:02}.txt, then `cargo test --bin day_{day:02}`",
        path.display()
    ))
}

fn main() {
    match parse_day(env::args().nth(1)).and_then(scaffold) {
        Ok(message) => println!("{message}"),
        Err(message) => {
            eprintln!("{message}");
            process::exit(1);
        }
    }
}
