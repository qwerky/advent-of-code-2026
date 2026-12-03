use std::fs;
use std::collections::HashMap;
use std::iter::repeat_n;


pub fn part1() {

    let waypoints = "roygbv";

    let path = fs::read_to_string("resources/day2/input.txt").expect("Ooops no file");

    println!("Part 1 distance {}", solve(waypoints, path));
}

pub fn part2() {
    let waypoints = "roygbv";

    let path = fs::read_to_string("resources/day2/input.txt").expect("Ooops no file");

    // Count frequencies
    let mut frequencies:HashMap<char, usize> = HashMap::new();
    for c in path.chars() {
        *frequencies.entry(c).or_insert(0) += 1;
    }

    // Build a new path
    let mut long_path = String::new();

    long_path.extend(repeat_n(&'r', frequencies.get(&'r').copied().unwrap_or(0)));
    long_path.extend(repeat_n(&'v', frequencies.get(&'v').copied().unwrap_or(0)));
    long_path.extend(repeat_n(&'b', frequencies.get(&'b').copied().unwrap_or(0)));
    long_path.extend(repeat_n(&'g', frequencies.get(&'g').copied().unwrap_or(0)));
    long_path.extend(repeat_n(&'y', frequencies.get(&'y').copied().unwrap_or(0)));
    long_path.extend(repeat_n(&'o', frequencies.get(&'o').copied().unwrap_or(0)));

    println!("Part 2 distance {}", solve(waypoints, long_path));
}


fn solve(waypoints: &str, path: String) -> usize {

    // Start at 'r'
    let mut index = 0;
    
    let mut distance = 0;
    
    for c in path.chars() {
        let next_index = waypoints.find(c).expect("Can't find character in waypoints");
    
        if index == next_index {
            distance += 6;
        } else if next_index > index {
            distance += next_index - index;
        } else if next_index < index {
            distance += 6 - index + next_index;
        }
        index = next_index;
    }
    return distance;
    
}

