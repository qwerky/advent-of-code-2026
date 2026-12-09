use crate::util::Grid;

pub fn part1() {

    let mut grid = Grid::read("resources/day9/input.txt");

    while pass_and_fill(&mut grid) {}

    let time = pass_and_time(&grid);
    println!("Time is {}", time);

}



fn pass_and_fill(grid: &mut Grid ) -> bool {
    let mut filled = false;
    for row in 0..grid.height() {
        for col in 0..grid.width() {
            if try_fill(grid, col, row) {
                filled = true;
            }
        }
    }
    return filled;
}


fn try_fill(grid: &mut Grid, col: usize, row: usize) -> bool {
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
            return false;
        }


        return true;
    } else {
        // Not a '.' so don't attempt to fill
        return false;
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

        while pass_and_fill(&mut grid) {}

        assert_eq!(pass_and_time(&grid), 290521);
    }

    #[test]
    fn try_fill_corners_test() {
        let mut grid = Grid::new();
        grid.add_row("...".to_string());
        grid.add_row("...".to_string());
        grid.add_row("...".to_string());

        assert!(try_fill(&mut grid, 0, 0));
        assert_eq!(grid.get(0, 0), 'F');

        assert!(try_fill(&mut grid, 2, 0));
        assert_eq!(grid.get(2, 0), '7');

        assert!(try_fill(&mut grid, 0, 2));
        assert_eq!(grid.get(0, 2), 'L');

        assert!(try_fill(&mut grid, 2, 2));
        assert_eq!(grid.get(2, 2), 'J');
    }
}