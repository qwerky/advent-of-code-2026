
/*
Break a string into the smallest sequence that can be repeated.
Strings are made of the characters r, o, y, g, b, v and ? where
the question mark is a wildcard which can match any character.
A repeated sequence can overflow the end of the string and be OK.

Sequences cannot contain repeat characters.

Examples;
"rgbrgbrgbr" can be created by repeating the sequence "rgb" which is length 3
"?rv" can be created by repeating the sequence "vr" which is length 2

*/

use std::{fs, io::{BufRead, BufReader}};

pub fn part1() {
    
    let reader = BufReader::new(fs::File::open("resources/day4/input.txt").expect("No file :("));
    let mut sum = 0;
    let mut count = 0;
    for line in reader.lines() {
        let barcode = line.expect("Failed to read line");
        // Loop through the possible sequence sizes
        for i in 1.. {
            if is_sequence(i, &barcode) {
                println!("{} for {}", i, barcode);
                count += 1;
                sum += i;
                break;
            }
        }
    }
    println!("Total instructions {} for {} barcodes", sum, count);
}

pub fn part2() {
    let input = fs::read_to_string("resources/day4/input.txt").expect("No file :(");

    // Join every line into one big barcode, dropping newlines and any other whitespace
    let barcode: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    for i in 1.. {
        if is_sequence(i, &barcode) {
            println!("{} for {}", i, barcode);
            break;
        }
    }
}


fn is_sequence(len: usize, s: &str) -> bool {

    /* Strategy: 
    Compare characters of s at interals of len and check for conflict, ignoring '?'

    Example
       "rgbrgbrgbr" with len 1
        1111111111  - not all chars at 1 are the same!

       "rgbrgbrgbr" with len 2
        1212121212  - not all chars at 1 are the same!

       "rgbrgbrgbr" with len 3
        1231231231  - chars at 1 are all same, chars at 2 are all same, chars at 3 are all same - win!


    */

    for i in 1..len+1 {
        // Look at each character in s at position i, are they all the same, ignoring '?'
        let mut c = '?';
        let mut offset: usize = i - 1;

        while offset < s.len() {
            let this_c = s.as_bytes()[offset] as char;
            if this_c == '?' {
                offset += len;
                continue;
            } else if c == '?' {
                c = this_c;
            } else {
                if c != this_c {
                    return false;
                }
            }
            offset += len;
        }
    }
    
    return true;
}



#[cfg(test)]
mod tests {
    use crate::day4::day4::is_sequence;


    #[test]
    fn test1() {
        assert_eq!(is_sequence(1, "rrrrrr"), true);
        assert_eq!(is_sequence(1, "r?rrr?"), true);
        assert_eq!(is_sequence(1, "??????"), true);
        assert_eq!(is_sequence(1, "rrorrr"), false);
    }

    // Given tests
    #[test]
    fn test2() {
        assert_eq!(is_sequence(1, "rgbrgbrgbr"), false);
        assert_eq!(is_sequence(2, "rgbrgbrgbr"), false);
        assert_eq!(is_sequence(3, "rgbrgbrgbr"), true);

        assert_eq!(is_sequence(1, "?rv"), false);
        assert_eq!(is_sequence(2, "?rv"), true);

        assert_eq!(is_sequence(1, "o??v???y"), false);
        assert_eq!(is_sequence(2, "o??v???y"), false);
        assert_eq!(is_sequence(3, "o??v???y"), false);
        assert_eq!(is_sequence(4, "o??v???y"), false);
        assert_eq!(is_sequence(5, "o??v???y"), true);

        assert_eq!(is_sequence(1, "??bg?v??"), false);
        assert_eq!(is_sequence(2, "??bg?v??"), false);
        assert_eq!(is_sequence(3, "??bg?v??"), false);
        assert_eq!(is_sequence(4, "??bg?v??"), true);

        assert_eq!(is_sequence(1, "??b?????"), true);

        assert_eq!(is_sequence(1, "???"), true);
    }

    // Part 2 test
    #[test]
    fn test3() {
        assert_eq!(is_sequence(16, "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"), true);
    }
}