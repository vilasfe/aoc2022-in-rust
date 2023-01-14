use std::collections::HashMap;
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

        let mut game_board = GameBoard::new();
        let mut wind_index = 0;

        game_board.print();
        println!("");

        // Play game
        // let max_iter = 2022;
        let max_iter = 1_000_000_000_000;
        let mut shape_type = 0;
        let mut cycle_finder: HashMap<CycleFinderKey, CycleFinderValue> = HashMap::new();
        for i_turn in 0..max_iter {
        // for i_turn in 0..10 {
            let current_shape: Shape = Shape::get_next_shape(&mut shape_type);

            game_board.drop_shape(&current_shape, &wind, &mut wind_index);

            // game_board.print();
            // println!("");

            // Check the cycle finder for a repeat
            if game_board.current_top < 5 {
                continue;
            }
            let mut last4 = game_board.cells.row(game_board.current_top -1);
            last4.append(&mut game_board.cells.row(game_board.current_top -2));
            last4.append(&mut game_board.cells.row(game_board.current_top -3));
            last4.append(&mut game_board.cells.row(game_board.current_top -4));
            let key = CycleFinderKey {
                shape_num: shape_type,
                wind_num: wind_index,
                last4: last4,
            };

            if i_turn > wind.len() {
                if let Some(entry) = cycle_finder.get(&key) {
                    let delta_height = game_board.current_top - 1 - entry.height;
                    let delta_turns = i_turn - entry.drops + 1;
                    println!("Currently at height {} after {} drops", game_board.current_top - 1, i_turn);
                    println!("Found match at height {} and drops {}", entry.height, entry.drops);
                    println!("Increase of {} rows for every {} drops", delta_height, delta_turns);
                    let remaining_turns = max_iter - entry.drops;
                    let div = remaining_turns / delta_turns;
                    let mmod = remaining_turns % delta_turns;
                    let predicted_top = entry.height + delta_height * div;
                    println!("Top will be {} after {} more turns", predicted_top, remaining_turns);
                    println!("With {} drops left over for a total of {}", mmod, remaining_turns);
                    println!("div = {}, mmod = {}", div, mmod);
                    // Since we're bailing out anyway, go ahead and drop the rest
                    let old_top = game_board.current_top - 1;
                    for _i_mod_turn in 0..mmod {
                        let mod_shape: Shape = Shape::get_next_shape(&mut shape_type);
                        game_board.drop_shape(&mod_shape, &wind, &mut wind_index);
                    }

                    println!("Leftover shapes yield {} additional height", game_board.current_top - 1 -old_top);

                    println!("So the actual predicted total is {}", predicted_top + game_board.current_top - 1 - old_top);

                    break;
                } else {
                    cycle_finder.insert(key, CycleFinderValue{ height: game_board.current_top - 1, drops: i_turn + 1 });
                }
            } else {
                cycle_finder.insert(key, CycleFinderValue{ height: game_board.current_top - 1, drops: i_turn + 1 });
            }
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

#[derive(Eq, Hash, PartialEq)]
struct CycleFinderKey {
    shape_num: usize,
    wind_num: usize,
    last4: Vec<char>,
}

struct CycleFinderValue {
    height: usize,
    drops: usize,
}

struct Shape {
    cells: Matrix<char>,
}

impl Shape {
    fn get_next_shape(shape_type: &mut usize) -> Shape {
        let current_shape: Shape;
        match shape_type {
            0 => current_shape = Shape::create_horiz(),
            1 => current_shape = Shape::create_cross(),
            2 => current_shape = Shape::create_angle(),
            3 => current_shape = Shape::create_vert(),
            4 => current_shape = Shape::create_square(),
            _ => process::exit(1),
        }
        // Increment the shape
        *shape_type = (*shape_type + 1) % 5;
        return current_shape;
    }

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

    fn drop_shape(&mut self, shape: &Shape, wind: &Vec<i32>, wind_idx: &mut usize) {
        let mut fixed = false;
        let mut shape_bottom = self.current_top + 3;
        let mut shape_left = 3;

        while ! fixed {
            // println!("Attempting to move {} because of wind", wind[wind_idx]);
            if ! self.collides(&shape, (shape_left + wind[*wind_idx]).try_into().unwrap(), shape_bottom) {
                // println!("Moving {} because of wind", wind[wind_index]);
                shape_left += wind[*wind_idx];
            } else {
                // println!("Wind collision at {}, {}", shape_left, shape_bottom);
            }

            // Check for moving onto something below
            if self.collides(&shape, shape_left.try_into().unwrap(), shape_bottom - 1) {
                fixed = true;
                self.add_shape(&shape, shape_left.try_into().unwrap(), shape_bottom);
            } else {
                shape_bottom -= 1;
            }
            *wind_idx = (*wind_idx + 1) % wind.len();
        }

    }

    fn add_shape(&mut self, shape: &Shape, left: usize, bottom: usize) {
        while self.cells.y_size - 8 < shape.cells.y_size + bottom {
            // println!("Adding a row");
            let _ = &self.cells.add_row("|.......|".chars().collect());
            // println!("y_size = {}", self.cells.y_size);
        }

        for x in 0..shape.cells.x_size {
            for y in 0..shape.cells.y_size {
                if shape.cells.get(x, y) == '#' {
                    let _ = &self.cells.set(x + left, y + bottom, '#');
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


