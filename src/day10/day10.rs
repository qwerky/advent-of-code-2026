use std::{collections::{HashSet, VecDeque}, fs, io::{BufRead, BufReader}};

use crate::util::Grid;

pub fn part1() {

    let reader = BufReader::new(fs::File::open("resources/day10/input.txt").expect("No file :("));

    let mut grid = Grid::new();
    let mut result: i64 = 1;

    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        if line.is_empty() {
            result *= solve_region(&grid);
            grid = Grid::new();
        } else {
            grid.add_row(line);
        }
    }

    // Solve the last region, which won't be detected by an empty line in the main loop
    result *= solve_region(&grid);

    println!("Total instructions is {}", result);

}


/// Solves a region, returning the sum of the min distances for all @ characters
/// to move to S characters in each of the mazes in the region.
/*  A region looks like this;

    ###################
    #@#...#@....#@....#
    #.#.#.#.###.#.#####
    #...#.#.#.#.#.#...#
    #.#####.#.#.#.#.#.#
    #....S#...#S#...#S#
    ###################

    - it has multiple mazes
    - mazes do not overlap; each maze only has one @ and S
    - mazes are bounded by #, paths never touch border
*/
fn solve_region(grid: &Grid) -> i64 {
    let mut result: i64 = 0;
    for x in 1..grid.width() {
        for y in 1..grid.height() {
            if grid.get(x, y) == '@' {
                result += count_steps(&grid, x, y);
            }
        }
    }
    return result;
}


/// Performs path finding to count and return the shortest number of
/// steps to get from the given x,y to any point with character S
fn count_steps(grid: &Grid, x: usize, y: usize) -> i64 {

    // Use BFS to search for S

    // Work q containing coords left to explore along with their distance
    let mut q = VecDeque::new();

    // Set of visited coords
    let mut visited:HashSet<(usize,usize)> = HashSet::new();

    q.push_back((x,y,0));
    while let Some(v) = q.pop_front() {
        if grid.get(v.0, v.1) == 'S' {
            // Found the exit, just return the distance
            return v.2;
        }

        // For each neighbour
        for n in get_neighbours(&grid, v.0, v.1) {
            // If we haven't visited the coord
            if visited.insert(n) {
                // Add it to the work q with a distance of 1 more than this coord
                q.push_back((n.0, n.1, v.2+1));
            }
        }
    }
    panic!("Searched but failed to find S");
}



fn get_neighbours(grid: &Grid, x: usize, y: usize) -> Vec<(usize, usize)> {
    let mut result = Vec::new();

    if matches!(grid.get(x+1, y), '.' | 'S') {
        result.push((x+1, y));
    }
    if matches!(grid.get(x-1, y), '.' | 'S') {
        result.push((x-1, y));
    }
    if matches!(grid.get(x, y+1), '.' | 'S') {
        result.push((x, y+1));
    }
    if matches!(grid.get(x, y-1), '.' | 'S') {
        result.push((x, y-1));
    }

    return result;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_steps_test1() {
        let mut grid = Grid::new();
        grid.add_row("#######".to_string());
        grid.add_row("#@#...#".to_string());
        grid.add_row("#.#.#.#".to_string());
        grid.add_row("#...#.#".to_string());
        grid.add_row("#.#####".to_string());
        grid.add_row("#....S#".to_string());
        grid.add_row("#######".to_string());

        assert_eq!(count_steps(&grid, 1, 1), 8);
    }

    #[test]
    fn solve_region_test1() {
        let mut grid = Grid::new();
        grid.add_row("###################".to_string());
        grid.add_row("#@#...#@....#@....#".to_string());
        grid.add_row("#.#.#.#.###.#.#####".to_string());
        grid.add_row("#...#.#.#.#.#.#...#".to_string());
        grid.add_row("#.#####.#.#.#.#.#.#".to_string());
        grid.add_row("#....S#...#S#...#S#".to_string());
        grid.add_row("###################".to_string());

        assert_eq!(solve_region(&grid), 28);
    }

}
