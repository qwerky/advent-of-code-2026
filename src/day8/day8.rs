
pub fn part1() {

    let seed = "mrsnwqfb";
    let start: usize = 1631;
    let length: usize = 16;

    let result = find(seed, start, length);
    println!("Part 1 answer is {}", result);

}


fn find(seed: &str, start: usize, length: usize) -> String {
    let mut n: usize = 1;
    let required_length: usize = start + length;
    let mut s = seed.to_string();
    loop {
        s = extend(&s, n);
        if s.len() > required_length {
            return s[start-1..required_length-1].to_string();
        } else {
            n += 1;
        }
    }
}

// 01234      012345
// abcde      abcdea
// ^    v      ^^
// abcdef     abcdeacb
// n=1        n=2
// s=0 e=1    s=1 e=3
fn extend(s: &str, n: usize) -> String {
    let ext: String = s[n-1..2*n-1].chars().rev().collect();
    return [s, ext.as_str()].concat();
}


pub fn part2() {
    let seed = "mrsnwqfb";
    let start: usize = 1631 + 100000000000000;
    let length: usize = 16;

    let result = find_backwards(seed, start, length);
    println!("Part 2 answer is {}", result);
}

/* Find backwards using a recursive method to go char by char
 */
fn find_backwards(seed: &str, start: usize, length: usize) -> String {
    (start - 1..start - 1 + length)
        .map(|p| char_at(seed.as_bytes(), p) as char)
        .collect()
}

/* The character at position p was added at step n, with offset j
   We can recurse backwards on the position at 2n - 2 - j until
   that position is within the original seed.
 */
fn char_at(seed: &[u8], p: usize) -> u8 {
    // Exit case - position p is in the seed
    if p < seed.len() {
        return seed[p];
    }
    // find the step n whose appended block contains p
    let mut n = 1;
    let mut block_start = seed.len();
    while block_start + n <= p {
        block_start += n;
        n += 1;
    }
    let j = p - block_start;
    char_at(seed, 2 * n - 2 - j)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extend_test() {
        assert_eq!(extend("abcde", 1), "abcdea");
        assert_eq!(extend("abcdea", 2), "abcdeacb");
        assert_eq!(extend("abcdeacb", 3), "abcdeacbedc");
        assert_eq!(extend("abcdeacbedc", 4), "abcdeacbedccaed");
        assert_eq!(extend("abcdeacbedccaed", 5), "abcdeacbedccaedebcae");
        assert_eq!(extend("abcdeacbedccaedebcae", 6), "abcdeacbedccaedebcaecdebca");
        assert_eq!(extend("abcdeacbedccaedebcaecdebca", 7), "abcdeacbedccaedebcaecdebcaaccdebc");
        assert_eq!(extend("abcdeacbedccaedebcaecdebcaaccdebc", 8), "abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb");
        assert_eq!(extend("abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb", 9), "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde");
        assert_eq!(extend("abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde", 10), "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd");
        assert_eq!(extend("abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd", 11), "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc");
    }

    #[test]
    fn find_test() {
        assert_eq!(find("abcde", 60, 8), "dceacbed");
    }
}

