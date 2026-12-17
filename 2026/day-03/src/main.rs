use std::println;
use std::{collections::HashMap};

fn main() {
    // https://adventofcode.com/2026/day/3

    let input = include_str!("input.txt");
    let result = part1(input);
    // let result2 = part2(input.as_str());
    
    println!("Part 1: {}", result);
    // println!("Part 2: {}", result2);
}

fn parse_input(input: &str) -> Vec<Vec<char>> {
    let parsed_input = 
        input
        .split("\n")
        .map(|line| {
            line
            .split(" ")
            .map(|x| x.parse::<char>().unwrap())
            .collect::<Vec<char>>()
        })
        .collect::<Vec<Vec<char>>>();

    return parsed_input;
}

fn part1(input: &str) -> i64{
    let parsed_input = 
        parse_input(input);
    
    return 0;
}

fn part2(input: &str) -> i64{
    let parsed_input = 
        parse_input(input);

    return 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parsing_1() {
        let test_input = include_str!("input.txt");
        let result = parse_input(test_input);
        assert_eq!(result[0][0], '.');
    }

    #[test]
    fn test_example_1() {
        let example1 = 
"#...#
.....
.....
.....
#...#";
        
        assert_eq!(part1(example1), 1);
        let example1 = 
"#.###
.##.#
##.##
.#.#.
.##.#";
        
        assert_eq!(part1(example1), 1);
        let example1 = 
"#..#
.##.
.##.
#..#";
        
        assert_eq!(part1(example1), 2);
        let example1 = 
"#.#.#
.....
#.#.#
.....
#.#.#";
        
        assert_eq!(part1(example1), 5);
        let example1 = 
"#####
#####
#####
#####
#####";
        
        assert_eq!(part1(example1), 30);
    }

}