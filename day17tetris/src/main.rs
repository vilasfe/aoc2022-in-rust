use std::env;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::process;

pub mod matrix;

use crate::matrix::Matrix;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing args: {err}");
        process::exit(1);
    });

    println!("Reading file {}", config.file_path);

    let mut wind: Vec<i32> = Vec::new();

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                for c in l.chars() {
                    if c == '>' {
                        wind.push(1);
                    } else {
                        wind.push(-1);
                    }
                }
            }
        }

        let mut shape_type = 0;
        let mut game_board = GameBoard::new();
        let mut wind_index = 0;

        game_board.print();
        println!("");

        // Play game
        let max_iter = 2022;
        for i_turn in 0..max_iter {
        // for i_turn in 0..10 {
            let current_shape: Shape;
            match shape_type {
                0 => current_shape = Shape::create_horiz(),
                1 => current_shape = Shape::create_cross(),
                2 => current_shape = Shape::create_angle(),
                3 => current_shape = Shape::create_vert(),
                4 => current_shape = Shape::create_square(),
                _ => process::exit(1),
            }

            let mut fixed = false;
            let mut shape_bottom = game_board.current_top + 3;
            let mut shape_left = 3;

            while ! fixed {

                // println!("Attempting to move {} because of wind", wind[wind_index]);
                if ! game_board.collides(&current_shape, (shape_left + wind[wind_index]).try_into().unwrap(), shape_bottom) {
                    // println!("Moving {} because of wind", wind[wind_index]);
                    shape_left += wind[wind_index];
                } else {
                    // println!("Wind collision at {}, {}", shape_left, shape_bottom);
                }

                // Check for moving onto something below
                if game_board.collides(&current_shape, shape_left.try_into().unwrap(), shape_bottom - 1) {
                    fixed = true;
                    game_board.add_shape(&current_shape, shape_left.try_into().unwrap(), shape_bottom);
                } else {
                    shape_bottom -= 1;
                }

                wind_index = (wind_index + 1) % wind.len();
            }

            // Check for a repeat once the wind input has cycled at least once
            if i_turn >= wind.len() {
                if game_board.cells.row(game_board.current_top-1) == game_board.cells.row(1) {
                    println!("Maybe a pattern is starting at top = {} and turn = {}", game_board.current_top, i_turn);
                }
                // else {
                //     println!("{:?} != {:?}", game_board.cells.row(game_board.current_top-1), game_board.cells.row(1));
                // }
            }

            // Increment the shape
            shape_type = (shape_type + 1) % 5;
            // game_board.print();
            // println!("");
        }

        // Print results
        println!("Your stack is {} units tall", game_board.current_top - 1);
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
            return Err("no filename arg provided");
        }
        let file_path = args[1].clone();
        Ok(Config { file_path })
    }
}

struct Shape {
    cells: Matrix<char>,
}

impl Shape {
    fn create_horiz() -> Shape {
        let mut cells: Matrix<char> = Matrix::new();
        cells.add_row("####".chars().collect());
        return Shape{ cells: cells };
    }

    fn create_cross() -> Shape {
        let mut cells: Matrix<char> = Matrix::new();
        cells.add_row(".#.".chars().collect());
        cells.add_row("###".chars().collect());
        cells.add_row(".#.".chars().collect());
        return Shape{ cells: cells };
    }

    fn create_angle() -> Shape {
        let mut cells: Matrix<char> = Matrix::new();
        cells.add_row("###".chars().collect());
        cells.add_row("..#".chars().collect());
        cells.add_row("..#".chars().collect());
        return Shape{ cells: cells };
    }

    fn create_vert() -> Shape {
        let mut cells: Matrix<char> = Matrix::new();
        for _ in 0..4 {
            cells.add_row("#".chars().collect());
        }
        return Shape{ cells: cells };
    }

    fn create_square() -> Shape {
        let mut cells: Matrix<char> = Matrix::new();
        cells.add_row("##".chars().collect());
        cells.add_row("##".chars().collect());
        return Shape{ cells: cells };
    }
}

struct GameBoard {
    cells: Matrix<char>,
    current_top: usize,
}

impl GameBoard {
    fn new() -> GameBoard {
        let mut cells: Matrix<char> = Matrix::new();

        cells.add_row("+-------+".chars().collect());

        for _ in 0..8 {
            cells.add_row("|.......|".chars().collect());
        }

        return GameBoard{ cells: cells, current_top: 1 };
    }

    fn add_shape(&mut self, shape: &Shape, left: usize, bottom: usize) {
        while self.cells.y_size - 8 < shape.cells.y_size + bottom {
            // println!("Adding a row");
            &self.cells.add_row("|.......|".chars().collect());
            // println!("y_size = {}", self.cells.y_size);
        }

        for x in 0..shape.cells.x_size {
            for y in 0..shape.cells.y_size {
                if shape.cells.get(x, y) == '#' {
                    &self.cells.set(x + left, y + bottom, '#');
                }
            }
        }

        self.current_top = self.current_top.max(bottom + shape.cells.y_size);
        // println!("Current top is {}", self.current_top);
    }

    fn collides(&self, shape: &Shape, left: usize, bottom: usize) -> bool {
        // println!("Checking left={} bottom={}", left, bottom);
        if left == 0 || bottom == 0 {
            return true;
        }

        if left + shape.cells.x_size >= self.cells.x_size {
            return true;
        }

        for x in 0..shape.cells.x_size {
            for y in 0..shape.cells.y_size {
                let shape_char = shape.cells.get(x, y);
                // println!("looking for game char {}, {}", left+x, bottom+y);
                let game_char = self.cells.get(left + x, bottom + y);
                if shape_char == '#' && game_char == '#' {
                    return true;
                }
            }
        }

        return false;
    }

    fn print(&self) {
        for y in (0..self.cells.y_size).rev() {
            let mut line: String = "".to_string();
            for x in 0..self.cells.x_size {
                line += self.cells.get(x, y).to_string().as_str();
            }
            println!("{}", line);
        }
    }
}


