
use std::{collections::HashMap, fs, io::{BufRead, BufReader}};

/*
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
*/
pub fn part1() {

    let reader = BufReader::new(fs::File::open("resources/day7/input.txt").expect("No file :("));


    let mut known_locations: HashMap<String, (i32, i32)> = HashMap::new();
    let mut from_locations: HashMap<String, (String, i32, i32)> = HashMap::new();
    let mut between_locations: HashMap<String, (String, String)> = HashMap::new();

    for line in reader.lines() {
        let location = line.expect("Failed to read line");

        // Locations are in three formats;
        if location.contains("at") {
            // a is at x,y
            let tokens: Vec<&str> = location.split(' ').collect();
            let key = tokens[0];
            let (x, y) = tokens[tokens.len() - 1].split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            known_locations.insert(key.to_string(), (x, y));
        } else if location.contains("from") {
            // a is x,y from b
            let tokens: Vec<&str> = location.split(' ').collect();
            let key = tokens[0];
            let (x, y) = tokens[tokens.len() - 3].split_once(',').unwrap();
            let x= x.parse().unwrap();
            let y= y.parse().unwrap();
            let from = tokens[tokens.len() - 1];
            from_locations.insert(key.to_string(), (from.to_string(), x, y));
        } else if location.contains("between") {
            // a is between b and c
            let tokens: Vec<&str> = location.split(' ').collect();
            let key = tokens[0];
            let a = tokens[tokens.len() - 3];
            let b = tokens[tokens.len() - 1];
            between_locations.insert(key.to_string(), (a.to_string(), b.to_string()));
        } else {
            panic!("Can't figure out what type of location it is");
        }
    }








    // Repeatedly check from_locations and between_locations to find
    // items where the thing its from or between are known, then we can
    // add it to the known_locations and remove it from the other map

    // TODO
    // so far we are only doing half a job
    // we look for "a is x,y from b" on the assumption that we're trying to find where a is and b might be known,
    //   but it also works the other way. If we know where a is, then we can work out where b is.
    let mut finished = false;
    while !finished {
        if let Some(a)= find_from(&known_locations, &from_locations) {
            // a is found.1, found.2 from found.0 and found.0 is known
            let found = from_locations.remove(&a).expect("Not found");
            let known_x_y = known_locations.get(&found.0).expect("Not found");
            known_locations.insert(a, (known_x_y.0 + found.1, known_x_y.1 + found.2));
        } else if let Some(a) = find_between(&known_locations, &between_locations) {
            // a is between found.0 and found.1
            let known_a_b = between_locations.remove(&a).expect("Not found");
            // get the x,y of the known a and b
            let known_a_coords = known_locations.get(&known_a_b.0).expect("Not found");
            let known_b_coords = known_locations.get(&known_a_b.1).expect("Not found");

            let x = (known_a_coords.0 + known_b_coords.0) / 2;
            let y = (known_a_coords.1 + known_b_coords.1) / 2;
                        
            known_locations.insert(a, (x, y));

        } else {
            finished = true;
            if from_locations.len() > 0 {
                panic!("Finished but there are still {} from_locations", from_locations.len());
            }
            if between_locations.len() > 0 {
                panic!("Finished but there are still {} between_locations", between_locations.len());
            }
        }

        // We don't need to solve all locations, just find the shovel
        if let Some(loc) = known_locations.get("SHOVEL") {
            println!("Shovel found at {}, {}", loc.0, loc.1);
            return;
        }
        
    }

}

/* Finds an entry "A is x,y from B" where B is in a known location
 */
fn find_from(known_locations: &HashMap<String, (i32, i32)>, from_locations: &HashMap<String, (String, i32, i32)>) -> Option<String> {
    // For each "from" location
    for (k, v) in from_locations {
        // If B is a known location
        if known_locations.contains_key(&v.0) {
            // Return the "from" key, ie A
            return Option::Some(k.clone());
        }
    }
    return Option::None;
}


/* Finds an entry "A is between B and C" where both B and C are known locations
 */
fn find_between(known_locations: &HashMap<String, (i32, i32)>, between_locations: &HashMap<String, (String, String)>) -> Option<String> {
    // For each "between location"
    for (k, v) in between_locations {
        // If both B and C are known
        if known_locations.contains_key(&v.0) && known_locations.contains_key(&v.1){
            // Return the "between" key, ie A
            return Option::Some(k.clone());
        }
    }
    return Option::None;
}

