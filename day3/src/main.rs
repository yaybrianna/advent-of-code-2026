#[path = "./utils/file.rs"]
mod file;

use std::{println, vec};

use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[arg(short, long, value_name = "FILE", required = true)]
    file: String,
}

type Grid = Vec<Vec<char>>;

fn main() {
    let cli = Cli::parse();
    let file_path = cli.file;
    let raw_data = file::load_file(&file_path);
    let grid = raw_data_to_grid(&raw_data);
    let square_count = get_square_count(grid.clone());
    let rotated_count = get_rotated_count(grid.clone());

    println!("Square Count: {}", square_count);
    println!("Sq+rot8d Count: {}", rotated_count+square_count);
}

fn get_rotated_count(grid: Grid) -> i32 {
    let mut count = 0;
    let width = grid[0].len();
    let height = grid.len();

    for y in 0..height - 1 {
        for x in 0..width - 1 {
            if grid[y][x] == '#' {
                for y2 in y + 1..height - 1 {
                    for x2 in x + 1..width {
                        //println!("({},{})", y2, x2);
                        if grid[y2][x2] == '#' {
                            let dx = x2 - x;
                            let dy = y2 - y;
                            let y3 = y2 + dx;
                            let x3 = x2 - dy;
                            let y4 = y3 - dy;
                            let x4 = x3 - dx;

                            if y3 < grid.len()
                                && x3 < grid[y].len()
                                && y4 < grid.len()
                                && x4 < grid[y].len()
                                && grid[y3][x3] == '#'
                                && grid[y4][x4] == '#'
                            {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    count
}

fn get_square_count(grid: Grid) -> i32 {
    let mut count = 0;
    for y in 0..grid.len() - 1 {
        for x in 0..grid[y].len() - 1 {
            if grid[y][x] == '#' {
                let mut offset = 1;
                while offset + x < grid[y].len() && offset + y < grid[x].len() {
                    let is_square = grid[y][x + offset] == '#'
                        && grid[y + offset][x] == '#'
                        && grid[y + offset][x + offset] == '#';
                    if is_square {
                        count += 1;
                    }
                    offset += 1;
                }
            }
        }
    }
    count
}

fn raw_data_to_grid(raw_data: &str) -> Grid {
    let mut grid = Vec::new();
    for line in raw_data.lines() {
        let mut row = Vec::new();
        for ch in line.chars() {
            row.push(ch);
        }
        grid.push(row);
    }
    grid
}
