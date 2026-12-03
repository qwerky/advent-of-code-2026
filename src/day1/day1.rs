use std::fs;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;


pub fn part1() {
    
    let file = fs::File::open("resources/day1/input.txt")
        .expect("Ooops");

    let reader = BufReader::new(file);

    let mut frequencies = HashMap::new();
    for line in reader.lines() {
        let line = line.expect("Failed to read line");

        // Insert or increment the frequency in the map
        *frequencies.entry(line).or_insert(0) += 1;
    }

    // Sort by frequency
    let mut sorted: Vec<_> = frequencies.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));

    // Multiply the first three for part 1
    let answer = sorted[0].0.parse::<u32>().unwrap() * sorted[1].0.parse::<u32>().unwrap() * sorted[2].0.parse::<u32>().unwrap();
    println!("Part 1 is {}", answer);

    // Multiple the last three for Part 2
    let l = frequencies.len();
    let answer = sorted[l-1].0.parse::<u32>().unwrap() * sorted[l-2].0.parse::<u32>().unwrap() * sorted[l-3].0.parse::<u32>().unwrap();
    println!("Part 2 is {}", answer);

}
