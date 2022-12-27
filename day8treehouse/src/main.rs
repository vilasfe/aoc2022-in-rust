use std::cmp;
use std::env;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing args: {err}");
        process::exit(1);
    });

    println!("Reading file {}", config.file_path);

    let mut forest: Matrix<char> = Matrix::new();

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                forest.add_row(l.chars().collect());
            }
        }
        // Print results
        let mut visible = 0;
        let mut best_view = 0;
        for x in 0..forest.x_size {
            for y in 0..forest.y_size {
                if directions_visible(&forest, x, y) > 0 {
                    visible += 1;
                    // println!("({}, {}) {} is visible", x, y, forest.get(x, y));
                // } else {
                    // println!("({}, {}) {} is invisible", x, y, forest.get(x, y));
                }
                best_view = cmp::max(best_view, scenic_score(&forest, x, y));
            }
        }
        println!("This forest has {} visible trees.", visible);
        println!("The tree with the best view has a score of {}.", best_view);
    }
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

struct Config {
    file_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 2 {
            return Err("no fiename arg provided");
        }
        let file_path = args[1].clone();
        Ok(Config { file_path })
    }
}

struct Matrix<T> {
    values: Vec<T>,
    x_size: usize,
    y_size: usize,
}

impl<T: std::marker::Copy> Matrix<T> {
    fn new() -> Matrix<T> {
        return Matrix {
            values: Vec::new(),
            x_size: 0,
            y_size: 0,
        };
    }

    fn add_row(&mut self, row: Vec<T>) {
        self.values.extend_from_slice(&row);
        self.x_size += 1;
        if self.y_size == 0 {
            self.y_size = row.len();
        }
    }

    fn get(&self, x: usize, y: usize) -> T {
        return self.values[y * self.y_size + x];
    }
}

fn directions_visible(m: &Matrix<char>, x: usize, y: usize) -> usize {
    let mut dirs: usize = 0;

    let height = m.get(x, y);

    // Check from top
    if y == 0 {
        dirs += 1;
    } else {
        let mut visible = true;
        for y_i in 0..y {
            if m.get(x, y_i) >= height {
                visible = false;
            }
        }
        if visible {
            dirs += 1;
        }
    }

    // Check from left
    if x == 0 {
        dirs += 1;
    } else {
        let mut visible = true;
        for x_i in 0..x {
            if m.get(x_i, y) >= height {
                visible = false;
            }
        }
        if visible {
            dirs += 1;
        }
    }

    // Check from bottom
    if y == m.y_size - 1 {
        dirs += 1;
    } else {
        let mut visible = true;
        for y_i in (y+1..m.y_size).rev() {
            if m.get(x, y_i) >= height {
                visible = false;
            }
        }
        if visible {
            dirs += 1;
        }
    }

    // Check from right
    if x == m.x_size - 1 {
        dirs += 1;
    } else {
        let mut visible = true;
        for x_i in (x+1..m.x_size).rev() {
            if m.get(x_i, y) >= height {
                visible = false;
            }
        }
        if visible {
            dirs += 1;
        }
    }
    return dirs;
}

fn scenic_score(m: &Matrix<char>, x: usize, y: usize) -> usize {
    let height = m.get(x, y);

    let mut left_score = 0;
    let mut right_score = 0;
    let mut up_score = 0;
    let mut down_score = 0;

    // Check looking left
    if x == 0 {
        left_score = 0;
    } else {
        for x_i in (0..x).rev() {
            left_score += 1;
            if m.get(x_i, y) >= height {
                break;
            }
        }
    }

    // Check looking right
    if x == m.x_size - 1 {
        right_score = 0;
    } else {
        for x_i in x+1..m.x_size {
            right_score += 1;
            if m.get(x_i, y) >= height {
                break;
            }
        }
    }

    // Check looking up
    if y == 0 {
        up_score = 0;
    } else {
        for y_i in (0..y).rev() {
            up_score += 1;
            if m.get(x, y_i) >= height {
                break;
            }
        }
    }

    // Check looking down
    if y == m.y_size {
        down_score = 0;
    } else {
        for y_i in y+1..m.y_size {
            down_score += 1;
            if m.get(x, y_i) >= height {
                break;
            }
        }
    }

    return left_score * up_score * right_score * down_score;
}

