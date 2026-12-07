use std::collections::HashSet;

pub fn part1() {
    
    //  button           0     1      2     3    4    5   6     7    8
    //                 [oct] [bksp] [0->2] [*7] [9] [/2] [8] [1->9] [*5]

    let mut results: HashSet<String> = HashSet::new();
    for i in 0..9 {
        let digits_i = press(i, "0");
        for j in 0..9 {
            let digits_ij = press(j, &digits_i);
            for k in 0..9 {
                let digits_ijk = press(k, &digits_ij);
                results.insert(digits_ijk);
            }
        }
    }

    //Add up all the results
    let sum: i64 = results
        .iter()
        .map(|s| s.parse::<i64>().expect("Not a number"))
        .sum();
    println!("Sum of all results is {}", sum);
}



pub fn part2() {
    let mut results: HashSet<String> = HashSet::new();

    // We can only sensibly start with buttons 2, 4 and 6, so add those
    results.insert("2".to_string());
    results.insert("9".to_string());
    results.insert("8".to_string());

    
    loop {
        let mut new_results: HashSet<String> = HashSet::new();

        // For each entry in the set
        for digits in &results {

            // For each button
            for b in 0..9 {
                // Press the button
                let new_digits = press(b, &digits);

                // If the length of the new digits < 4 AND the new digits are not in the set
                if new_digits.len() < 5 && !results.contains(&new_digits) {
                    // ..then this is a new result
                    new_results.insert(new_digits);
                }
            }
        }

        // There's probably an optimisation in here where we only need to loop over the results
        // we added on the last pass, but it seems to run quick anyway so I cba.

        // If the last pass over the set created any new results
        if new_results.len() > 0 {
            // Add them
            results.extend(new_results);
        } else {
            // Exhausted possibilities
            break;
        }

    }

    //Add up all the results
    let sum: i64 = results
        .iter()
        .map(|s| s.parse::<i64>().expect("Not a number"))
        .sum();
    println!("Sum of all results is {}", sum);

}


// Buttons: [oct] [bksp] [0->2] [*7] [9] [/2] [8] [1->9] [*5]
fn press(button: i32, s: &str) -> String {
    match button {
        0 => oct(s),
        1 => bksp(s),
        2 => replace(s, '0', '2'),
        3 => mult(s, 7),
        4 => app(s, '9'),
        5 => div(s, 2),
        6 => app(s, '8'),
        7 => replace(s, '1', '9'),
        8 => mult(s, 5),
        _ => panic!("Unknown button {}", button),
    }
}

fn oct(s: &str) -> String {
    let n: i32 = s.parse().expect("Not a number");
    format!("{:o}", n)
}

fn bksp(s: &str) -> String {
    if s.len() <= 1 {
        return "0".to_string();
    }
    s[..s.len() - 1].to_string()
}

fn replace(s: &str, a: char, b: char) -> String {
    s.replace(a, &b.to_string())
}

fn mult(s: &str, a: i32) -> String {
    let n: i32 = s.parse().expect("Not a number");
    (n * a).to_string()
}

fn div(s: &str, a: i32) -> String {
    let n: i32 = s.parse().expect("Not a number");
    (n / a).to_string()
}

fn app(s: &str, a: char) -> String {
    if s == "0" {
        return a.to_string();
    }
    let mut result = s.to_string();
    result.push(a);
    return result;
}


#[cfg(test)]
mod tests {
    


    #[test]
    fn test1() {
        
    }
}