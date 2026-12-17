use core::panic;
use std::println;
use std::{collections::HashMap};

fn main() {
    // https://adventofcode.com/2026/day/2

    let raw_input = include_str!("input.txt");
    let input = "r".to_string() + raw_input;
    let result = part1(input.as_str());
    let result2 = part2(input.as_str());
    
    println!("Part 1: {}", result);
    println!("Part 2: {}", result2);
}

fn parse_input(input: &str) -> Vec<char> {
    let parsed_input = 
        input
        .chars()
        .collect();

    return parsed_input;
}


fn distance(path: &str) -> i64 {
    let dist = match path{
        "rr" => 6,
        "ro" => 1,
        "ry" => 2,
        "rg" => 3,
        "rb" => 4,
        "rv" => 5,
        
        "oo" => 6,
        "oy" => 1,
        "og" => 2,
        "ob" => 3,
        "ov" => 4,
        "or" => 5,

        "yy" => 6,
        "yg" => 1,
        "yb" => 2,
        "yv" => 3,
        "yr" => 4,
        "yo" => 5,

        "gg" => 6,
        "gb" => 1,
        "gv" => 2,
        "gr" => 3,
        "go" => 4,
        "gy" => 5,

        "bb" => 6,
        "bv" => 1,
        "br" => 2,
        "bo" => 3,
        "by" => 4,
        "bg" => 5,

        "vv" => 6,
        "vr" => 1,
        "vo" => 2,
        "vy" => 3,
        "vg" => 4,
        "vb" => 5,
        _ => panic!("oops")
    };
    
    return dist;
}

fn run_distance(vec: Vec<char>) -> i64{
    let mut sum: i64 = 0;
    for (i, x) in vec.iter().enumerate(){
        if i+1 == vec.len(){ break;}
        let tmp_str: String = [x, vec.get(i+1).unwrap()].into_iter().collect();
        sum += distance(&tmp_str);
    }
    return sum;
}

fn part1(input: &str) -> i64{
    let parsed_input = 
        parse_input(input);
    
    return run_distance(parsed_input);
}

fn part2(input: &str) -> i64{
    let mut parsed_input = 
        parse_input(input);

    let distance_map = HashMap::from([
        ('r', 6),
        ('v', 5),
        ('b', 4),
        ('g', 3),
        ('y', 2),
        ('o', 1),
    ]);
    
    parsed_input
    .sort_by(|a, b|{
        let aa = distance_map.get(a);
        let bb = distance_map.get(b);
        if aa > bb{
            return std::cmp::Ordering::Less;
        }else if aa == bb {
            return std::cmp::Ordering::Equal;
        }
         else {
            return std::cmp::Ordering::Greater;
        }
    });

    let result = run_distance(parsed_input);

    return result;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parsing_1() {
        let test_input = include_str!("test_input.txt");
        let result = parse_input(test_input);
        assert_eq!(result[0], 'r');
    }

    #[test]
    fn test_example_1() {
        assert_eq!(part1("rroygbv"), 11);
        assert_eq!(part1("rvbgyor"), 30);
        assert_eq!(part1("rvvvvvv"), 35);
    }

    #[test]
    fn test_example_2() {
        assert_eq!(part2("rvrvbvg"), 33);
        assert_eq!(part2("rgroovyyoyo"), 55);
        assert_eq!(part2("rroygbvroygbvroygbv"), 103);
    }


}