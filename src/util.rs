#![allow(dead_code)]

use std::fs;
use std::io::{BufRead, BufReader};

#[derive(Clone)]
pub struct Grid {
    data: Vec<Vec<char>>
}

impl Grid {
    pub fn new() -> Grid {
        return Grid {
            data: Vec::new()
        }
    }

    pub fn read(file: &str) -> Grid {
        let mut grid = Grid::new();
        let reader = BufReader::new(fs::File::open(file).expect("No file :("));
        for line in reader.lines() {
            grid.add_row(line.expect("Bad line"));
        }
        return grid;
    }


    pub fn add_row(&mut self, row: String) {
        self.data.push(row.chars().collect());
    }

    pub fn get(&self, col: usize, row: usize) -> char {
        return self.data[row][col]
    }

    pub fn set(&mut self, col: usize, row: usize, c: char) {
        self.data[row][col] = c;
    }

    pub fn width(&self) -> usize {
        return self.data[0].len();
    }

    pub fn height(&self) -> usize {
        return self.data.len();
    }

    pub fn contains(&self, c: char) -> bool {
        return self.data.iter().any(|row| row.contains(&c));
    }

    pub fn print(&self) {
        for row in &self.data {
            for character in row {
                print!("{}", character);
            }
            println!();
        }
    }
}