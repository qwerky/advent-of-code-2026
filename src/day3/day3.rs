use crate::util::Grid;


pub fn part1() {

    let forest = Grid::read("resources/day3/input.txt");

    println!("Forest squares {}", count_squares(&forest));
}

fn count_squares(forest: &Grid) -> usize {

    let mut count = 0;
    for x in 0..forest.width() - 1 {
        for y in 0..forest.height() - 1 {
            // Is it a tree?
            if forest.get(x, y) == '#' {
                // Is it a square?
                count += count_squares_from_position(forest, x, y);
            }
        }
    }
    count
}

fn count_squares_from_position(forest: &Grid, x: usize, y: usize) -> usize {

    let mut count = 0;

    /*  forest is a grid that contains only two characters, '.' which represent empty space and '#'
        which represent trees for example here is a 5x5 forest with four trees, one in each corner of
        the forest;
        #...#
        .....
        .....
        .....
        #...#
    */

    for i in x + 1..forest.width() {
        if forest.get(i, y) == '#' {
            // (x, y) and (i, y) form two corners, so the side length is i - x
            let size = i - x;
            let bottom = y + size;

            // Check we aren't going to fall off the bottom
            if bottom < forest.height()
                // and check the other two corners
                && forest.get(x, bottom) == '#'
                && forest.get(i, bottom) == '#'
            {
                count += 1;
            }
        }
    }

     return count;
}

pub fn part2() {

    let forest = Grid::read("resources/day3/input.txt");

    println!("Forest squares {}", count_all_squares(&forest));
}

fn count_all_squares(forest: &Grid) -> usize {

    let mut count = 0;
    for x in 0..forest.width() - 1 {
        for y in 0..forest.height() - 1 {
            // Is it a tree?
            if forest.get(x, y) == '#' {
                // Is it a square?
                count += count_all_squares_from_position(forest, x, y);
            }
        }
    }
    count
}

fn count_all_squares_from_position(forest: &Grid, x: usize, y: usize) -> usize {

    let mut count = 0;

    /*  Counting all squares must account for non-orthogonal;
        .#...
        ....#
        .....
        #....
        ...#.
    */

    for i in x + 1..forest.width() {
        for j in y..forest.height() {
            if forest.get(i, j) == '#' {
                // (x, y) and (i, j) form the one edge, is there a square?
                let dx = i-x;
                let dy = j-y;

                // If the drop doesn't take the left corner out of bounds to the left
                if dy <= x {
                    // If the drop doesn't take the right corner out of bounds to the bottom
                    if j + dx < forest.height() {
                        // Check the left and right corners
                        if forest.get(x - dy, y + dx) == '#' && forest.get(i - dy, j + dx) == '#' {
                            count += 1;
                        }
                    }
                }

            }
        }
    }
     return count;
}

#[cfg(test)]
mod tests {
    use super::*;   // brings count_squares, Grid, etc. into scope

    fn grid_from(rows: &[&str]) -> Grid {
        let mut grid = Grid::new();
        for row in rows {
            grid.add_row(row.to_string());
        }
        grid
    }


     #[test]
    fn test1() {
        let forest = grid_from(&[
            "#...#",
            ".....",
            ".....",
            ".....",
            "#...#",
        ]);
        assert_eq!(count_squares(&forest), 1);
    }

    #[test]
    fn test2() {
        let forest = grid_from(&[
            ".#..#",
            ".....",
            ".....",
            ".#..#",
            ".....",
        ]);
        assert_eq!(count_squares(&forest), 1);
    }

    #[test]
    fn test3() {
        let forest = grid_from(&[
            ".....",
            ".....",
            ".##..",
            ".##..",
            ".....",
        ]);
        assert_eq!(count_squares(&forest), 1);
    }

    #[test]
    fn test4() {
        let forest = grid_from(&[
            "#.###",
            ".##.#",
            "##.##",
            ".#.#.",
            ".##.#",
        ]);
        assert_eq!(count_squares(&forest), 1);
    }

    #[test]
    fn test5() {
        let forest = grid_from(&[
            "#..#",
            ".##.",
            ".##.",
            "#..#",
        ]);
        assert_eq!(count_squares(&forest), 2);
    }

    #[test]
    fn test6() {
        let forest = grid_from(&[
            "#...#",
            ".....",
            "..#.#",
            ".....",
            "#.#.#",
        ]);
        assert_eq!(count_squares(&forest), 2);
    }

    #[test]
    fn test7() {
        let forest = grid_from(&[
            "#...#..",
            ".......",
            "..#...#",
            ".......",
            "#...#..",
            ".......",
            "..#...#",
        ]);
        assert_eq!(count_squares(&forest), 2);
    }

    #[test]
    fn test8() {
        let forest = grid_from(&[
            ".##..",
            ".##.#",
            ".....",
            "#.##.",
            "..##.",
        ]);
        assert_eq!(count_squares(&forest), 2);
    }

    #[test]
    fn test9() {
        let forest = grid_from(&[
            "#.#.#",
            ".....",
            "#.#.#",
            ".....",
            "#.#.#",
        ]);
        assert_eq!(count_squares(&forest), 5);
    }

    #[test]
    fn test10() {
        let forest = grid_from(&[
            "#####",
            "#####",
            "#####",
            "#####",
            "#####",
        ]);
        assert_eq!(count_squares(&forest), 30);
    }

    // Part 2 tests
    #[test]
    fn test11() {
        let forest = grid_from(&[
            "#...#",
            ".....",
            ".....",
            ".....",
            "#...#",
        ]);
        assert_eq!(count_all_squares(&forest), 1);
    }

    #[test]
    fn test12() {
        let forest = grid_from(&[
            ".#...",
            "....#",
            ".....",
            "#....",
            "...#.",
        ]);
        assert_eq!(count_all_squares(&forest), 1);
    }

    #[test]
    fn test13() {
        let forest = grid_from(&[
            "..#..",
            ".....",
            "#...#",
            ".....",
            "..#..",
        ]);
        assert_eq!(count_all_squares(&forest), 1);
    }

    #[test]
    fn test14() {
        let forest = grid_from(&[
            "....#..",
            ".......",
            "#......",
            ".......",
            "......#",
            ".......",
            "..#....",
        ]);
        assert_eq!(count_all_squares(&forest), 1);
    }

}