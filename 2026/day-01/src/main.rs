use std::{collections::{HashMap}};

fn main() {
    // https://adventofcode.com/2026/day/1

    let input = include_str!("input.txt");
    let result = part1(input);
    let result2 = part2(input);
    
    println!("Part 1: {}", result);
    println!("Part 2: {}", result2);
}

fn parse_input(input: &str) -> Vec<i64> {
    let parsed_input = 
        input
        .split("\n")
        .map(|x| x.split("   "))
        .flatten()
        .map(|x| x.parse::<i64>().unwrap())
        .collect();

    return parsed_input;
}

fn part1(input: &str) -> i64{
    let parsed_input = 
        parse_input(input);

    let mut hash_map: HashMap<i64, i64> = HashMap::new();
    for x in parsed_input {
        if !hash_map.contains_key(&x){ 
            hash_map.entry(x).insert_entry(1);
        }
        else {
            hash_map.entry(x).and_modify(|e| { *e += 1 });
        }
    };

    let mut vecern: Vec<_> = hash_map.iter().collect(); 
    vecern.sort_by_key(|a| a.1);

    let result = *vecern[vecern.len() - 1].0 * *vecern[vecern.len() - 2].0 * *vecern[vecern.len() - 3].0;

    return result;
}

fn part2(input: &str) -> i64{
    let parsed_input = 
        parse_input(input);

    let mut hash_map: HashMap<i64, i64> = HashMap::new();
    for x in parsed_input {
        if !hash_map.contains_key(&x){ 
            hash_map.entry(x).insert_entry(1);
        }
        else {
            hash_map.entry(x).and_modify(|e| { *e += 1 });
        }
    };

    let mut vecern: Vec<_> = hash_map.iter().collect(); 
    vecern.sort_by_key(|a| a.1);

    let result = *vecern[0].0 * *vecern[1].0 * *vecern[2].0;

    return result;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parsing_1() {
        let test_input = include_str!("test_input.txt");
        let result = parse_input(test_input);
        assert_eq!(result[0], 57);
    }

    #[test]
    fn test_part_1() {
        let test_input = include_str!("test_input.txt");
        let result = part1(test_input);

        assert_eq!(result, 186276);
    }

    #[test]
    fn test_part_2() {
        let test_input = include_str!("test_input.txt");
        let result = part2(test_input);

        assert_eq!(result, 193050);
    }


}