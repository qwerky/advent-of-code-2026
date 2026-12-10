use crate::util::Grid;

pub fn part1() {
    let mut grid = Grid::read("resources/day9/input.txt");

    pass_and_fill(&mut grid).ok();

    let time = pass_and_time(&grid);
    println!("Time is {}", time);
}

pub fn part2() {
    let mut grid = Grid::read("resources/day9/input.txt");

    let time = pass_and_guess(&mut grid).expect("Bad at guessing");
    println!("Time is {}", time);
}


fn pass_and_guess(grid: &mut Grid) -> Result<usize, Impossible> {

    // Fill the grid and deal with the result
    match pass_and_fill(grid) {
        // Finished with a result
        Ok(true) => return Ok(pass_and_time(grid)),
        // Finished but with no result
        Ok(false) => {
            // We made a pass, but didn't complete.
            // Make a copy of the grid and guess a position.
            for option in 0..2 {
                let mut copy = grid.clone();
                guess(&mut copy, option);
                if let Ok(time) = pass_and_guess(&mut copy) {
                    return Ok(time);
                }
            }
            return Err(Impossible);
        }
        // Found an impossible location; propogate error back
        Err(Impossible) => return Err(Impossible),
    }

    
}


/// Finds the first '.' which is unknown but only has two options, then makes a guess and changes the grid.
fn guess(grid: &mut Grid, option: usize) {
    for row in 0..grid.height() {
        for col in 0..grid.width() {
            if grid.get(col, row) == '.' {
                // Create 4 variables for the cardinal directions with each
                // indicating if a path is definitely blocked in that direction
                let above_blocked = row == 0 || matches!(grid.get(col, row-1), '#' | '-' | 'L' | 'J');
                let below_blocked = row == grid.height()-1 || matches!(grid.get(col, row+1), '#' | '-' | 'F' | '7');
                let left_blocked = col == 0 || matches!(grid.get(col-1, row), '#' | '|' | 'J' | '7');
                let right_blocked = col == grid.width()-1 || matches!(grid.get(col+1, row), '#' | '|' | 'F' | 'L');

                // Create 4 variables for the cardinal directions with each
                // indicating if a path is required in that direction
                let above_required = row > 0 && matches!(grid.get(col, row-1), '|' | 'F' | '7');
                let below_required = row < grid.height()-1 && matches!(grid.get(col, row+1), '|' | 'J' | 'L');
                let left_required = col > 0 && matches!(grid.get(col-1, row), '-' | 'F' | 'L');
                let right_required = col < grid.width()-1 && matches!(grid.get(col+1, row), '-' | 'J' | '7');

                let blocked_count = [above_blocked, below_blocked, left_blocked, right_blocked]
                    .iter().filter(|&&b| b).count();
                let required_count = [above_required, below_required, left_required, right_required]
                    .iter().filter(|&&r| r).count();

                // If there is one blocked and one required, then there are only two options
                if blocked_count == 1 && required_count == 1 {
                    if above_blocked {
                        if below_required {
                            grid.set(col, row, ['7','F'][option]);
                            return;
                        } else if left_required {
                            grid.set(col, row, ['7','-'][option]);
                            return;
                        } else if right_required {
                            grid.set(col, row, ['-','F'][option]);
                            return;
                        }
                    } else if below_blocked {
                        if above_required {
                            grid.set(col, row, ['L','J'][option]);
                            return;
                        } else if left_required {
                            grid.set(col, row, ['J','-'][option]);
                            return;
                        } else if right_required {
                            grid.set(col, row, ['-','L'][option]);
                            return;
                        }
                    } else if left_blocked {
                        if above_required {
                            grid.set(col, row, ['L','|'][option]);
                            return;
                        } else if below_required {
                            grid.set(col, row, ['F','|'][option]);
                            return;
                        } else if right_required {
                            grid.set(col, row, ['F','L'][option]);
                            return;
                        }
                    } else if right_blocked {
                        if above_required {
                            grid.set(col, row, ['J','|'][option]);
                            return;
                        } else if below_required {
                            grid.set(col, row, ['7','|'][option]);
                            return;
                        } else if left_required {
                            grid.set(col, row, ['J','7'][option]);
                            return;
                        }
                    }
                }
            }
        }
    }
    panic!("No two option guesses available");
}


/// Runs a pass over the grid, filling in any values that can be
///   inferred without guessing. Returns true if the grid is complete,
///   i.e. there are no dots left.
fn pass_and_fill(grid: &mut Grid ) -> Result<bool, Impossible> {
    loop {
        let mut complete = true;
        let mut filled = false;
        // Do a pass over the grid
        for row in 0..grid.height() {
            for col in 0..grid.width() {
                if try_fill(grid, col, row)? {
                    filled = true;
                }
                if grid.get(col, row) == '.' {
                    complete = false;
                }
            }
        }
        if !filled {
            return Ok(complete);
        }
    }
}

#[derive(Debug)]
struct Impossible;

fn try_fill(grid: &mut Grid, col: usize, row: usize) -> Result<bool, Impossible> {
    if grid.get(col, row) == '.' {
        // Create 4 variables for the cardinal directions with each
        // indicating if a path is definitely blocked in that direction
        let above_blocked = row == 0 || matches!(grid.get(col, row-1), '#' | '-' | 'L' | 'J');
        let below_blocked = row == grid.height()-1 || matches!(grid.get(col, row+1), '#' | '-' | 'F' | '7');
        let left_blocked = col == 0 || matches!(grid.get(col-1, row), '#' | '|' | 'J' | '7');
        let right_blocked = col == grid.width()-1 || matches!(grid.get(col+1, row), '#' | '|' | 'F' | 'L');

        // Create 4 variables for the cardinal directions with each
        // indicating if a path is required in that direction
        let above_required = row > 0 && matches!(grid.get(col, row-1), '|' | 'F' | '7');
        let below_required = row < grid.height()-1 && matches!(grid.get(col, row+1), '|' | 'J' | 'L');
        let left_required = col > 0 && matches!(grid.get(col-1, row), '-' | 'F' | 'L');
        let right_required = col < grid.width()-1 && matches!(grid.get(col+1, row), '-' | 'J' | '7');

        // Detect impossible location: a piece connects exactly two sides,
        // so 3+ blocked or 3+ required sides means there is no solution
        let blocked_count = [above_blocked, below_blocked, left_blocked, right_blocked]
            .iter().filter(|&&b| b).count();
        let required_count = [above_required, below_required, left_required, right_required]
            .iter().filter(|&&r| r).count();
        let impossible = blocked_count >= 3 || required_count >= 3;
        if impossible {
            return Err(Impossible);
        }

        if (above_blocked && below_blocked) || (left_required && right_required) {
            grid.set(col, row, '-');
        } else if (left_blocked && right_blocked) || (above_required && below_required) {
            grid.set(col, row, '|');
        } else if (above_blocked && left_blocked) || (below_required && right_required) {
            grid.set(col, row, 'F');
        } else if (above_blocked && right_blocked) || (below_required && left_required) {
            grid.set(col, row, '7');
        } else if (below_blocked && left_blocked) || (above_required && right_required) {
            grid.set(col, row, 'L');
        } else if (below_blocked && right_blocked) || (above_required && left_required) {
            grid.set(col, row, 'J');
        } else {
            return Ok(false);
        }

        // Check for a premature closed loop
        if grid.contains('.') && is_loop(grid, col, row) {
            return Err(Impossible);
        }

        return Ok(true);
    } else {
        // Not a '.' so don't attempt to fill
        return Ok(false);
    }
}


/// Detects a closed loop. Method assumes the grid still has unknown locations, i.e. at
///   least one '.' character still left.
fn is_loop(grid: &Grid, col: usize, row: usize) -> bool {
    let mut dx: isize = 0;
    let mut dy: isize = 0;
    let mut x= col;
    let mut y= row;
    let mut c = grid.get(col, row);

    // coord system, provide a bunch of starting directions depending on the character
    //    -y
    //
    // -x  0   x
    //            
    //     y
    match c {
        '-' => dx = 1,
        '|' => dy = 1,
        '7' => dy = 1,
        'F' => dy = 1,
        'J' => dy = -1,
        'L' => dy = -1,
        '.' => return false,
        _ => panic!("Unknown char")
    }

    loop {
        // Step to the next position
        x = x.checked_add_signed(dx).unwrap();
        y = y.checked_add_signed(dy).unwrap();

        // Are we back to the start?
        if x == col && y == row {
            return true;
        }

        // Get next character
        c = grid.get(x, y);
        if c == '.' {
            return false;
        }

        // Work out new direction, only need to consider corners
        (dx, dy) = match c {
            '7' | 'L' => (dy, dx),  // these corners trade directions
            'F' | 'J' => (-dy, -dx),    // these corners trade and invert directions
            _ => (dx, dy),  // must be - or | so no direction change
        };

    }
}


fn pass_and_time(grid: &Grid) -> usize {
    let mut time = 0;
    for row in 0..grid.height() {
        for col in 0..grid.width() {
            let c = grid.get(col, row);
            match c {
                '|' => time += 2 * (1 + row + 1000*col),
                '-' => time += 3 * (1 + row + 1000*col),
                'F' => time += 5 * (1 + row + 1000*col),
                '7' => time += 7 * (1 + row + 1000*col),
                'L' => time += 11 * (1 + row + 1000*col),
                'J' => time += 13 * (1 + row + 1000*col),
                '.' | '#' => {}
                _ => panic!("Unknown thing on the grid"),
            }
        }
    }

    return time;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pass_and_time_test1() {
        let mut grid = Grid::new();
        grid.add_row("F-7#F7".to_string());
        grid.add_row("L.....".to_string());
        grid.add_row("F..JF.".to_string());
        grid.add_row("L..7..".to_string());
        grid.add_row("F.....".to_string());
        grid.add_row("L-J#LJ".to_string());

        assert_eq!(pass_and_time(&grid), 290521);
    }

    #[test]
    fn pass_and_time_test2() {
        let mut grid = Grid::new();
        grid.add_row("F-7".to_string());
        grid.add_row("|#|".to_string());
        grid.add_row("L-J".to_string());

        assert_eq!(pass_and_time(&grid), 50104);
    }

        #[test]
    fn pass_and_time_test3() {
        let mut grid = Grid::new();
        grid.add_row("F7F-.....7".to_string());
        grid.add_row("|||F..|L..".to_string());
        grid.add_row("..||FJL-..".to_string());
        grid.add_row("...LJF-..J".to_string());
        grid.add_row("L..7#L..-7".to_string());
        grid.add_row("F..JF-.F7|".to_string());
        grid.add_row("|F7#L..|||".to_string());
        grid.add_row("|||F...JLJ".to_string());
        grid.add_row("||||..---7".to_string());
        grid.add_row("LJLJL----J".to_string());

        assert_eq!(pass_and_time(&grid), 1853455);
    }

    #[test]
    fn fill_then_time_test() {
        let mut grid = Grid::new();
        grid.add_row("...#..".to_string());
        grid.add_row("......".to_string());
        grid.add_row("F...F.".to_string());
        grid.add_row("L..7..".to_string());
        grid.add_row("......".to_string());
        grid.add_row("...#..".to_string());

        pass_and_fill(&mut grid).ok();

        assert_eq!(pass_and_time(&grid), 290521);
    }

    #[test]
    fn pass_and_guess_test() {
        let mut grid = Grid::new();
        grid.add_row("F-7#F7".to_string());
        grid.add_row("L.....".to_string());
        grid.add_row("F..JF.".to_string());
        grid.add_row("L..7..".to_string());
        grid.add_row("F.....".to_string());
        grid.add_row("L-J#LJ".to_string());

        assert_eq!(pass_and_guess(&mut grid).unwrap(), 662985);
    }

    #[test]
    fn try_fill_corners_test() {
        let mut grid = Grid::new();
        grid.add_row("...".to_string());
        grid.add_row("...".to_string());
        grid.add_row("...".to_string());

        assert!(try_fill(&mut grid, 0, 0).unwrap());
        assert_eq!(grid.get(0, 0), 'F');

        assert!(try_fill(&mut grid, 2, 0).unwrap());
        assert_eq!(grid.get(2, 0), '7');

        assert!(try_fill(&mut grid, 0, 2).unwrap());
        assert_eq!(grid.get(0, 2), 'L');

        assert!(try_fill(&mut grid, 2, 2).unwrap());
        assert_eq!(grid.get(2, 2), 'J');
    }
}