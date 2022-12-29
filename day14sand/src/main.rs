use std::cmp;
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

    let mut terrain: Matrix<char> = Matrix::new();

    let mut walls: Vec<Vec<(usize, usize)>> = Vec::new();

    let mut min_x: usize = 500;
    let mut max_x: usize = 500;
    let mut min_y: usize = 0;
    let mut max_y: usize = 0;

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                let mut xy_pairs: Vec<(usize, usize)> = Vec::new();
                let pairs: Vec<String> = l.split(" -> ").map(|s| s.to_string()).collect();
                // println!("Found wall with {} vertices", pairs.len());
                for p in pairs {
                    let split_p: Vec<String> = p.split(',').map(|s| s.to_string()).collect();
                    let x = split_p[0].parse::<usize>().unwrap();
                    let y = split_p[1].parse::<usize>().unwrap();
                    min_x = cmp::min(min_x, x);
                    max_x = cmp::max(max_x, x);
                    min_y = cmp::min(min_y, y);
                    max_y = cmp::max(max_y, y);
                    // println!("Pushing pair {}, {}", x, y);
                    xy_pairs.push((x, y));
                }
                walls.push(xy_pairs);
            }
        }
        // Build the matrix
        min_x -= 1;
        max_x += max_y;
        println!("Creating a matrix of x = {} to {} and y = {} to {}",
                 min_x, max_x, min_y, max_y);
        for _ in min_y..max_y+1 {
            terrain.add_row(
                std::iter::repeat('.').take(max_x+1).collect::<Vec<char>>()
                );
        }

        // Add the walls
        for w in walls {
            add_wall(&mut terrain, &w);
        }

        // print_terrain(&terrain);

        // Start adding sand
        let mut sand_count = 0;
        while add_sand(&mut terrain, 500) {
            // println!("Terrain after {} iterations:", sand_count);
            // print_terrain(&terrain);
            sand_count += 1;
        }
        // println!("Terrain after {} iterations:", sand_count);
        // print_terrain(&terrain);

        // Print results
        println!("Added {} grains of sand.", sand_count);

        // Find a floor and start the second problem
        max_y += 2;
        terrain.add_row(
            std::iter::repeat('.').take(max_x+1).collect::<Vec<char>>()
            );
        terrain.add_row(
            std::iter::repeat('#').take(max_x+1).collect::<Vec<char>>()
            );

        // print_terrain(&terrain);

        // Now add sand until overflow
        while add_sand(&mut terrain, 500) {
            sand_count += 1;
        }
        println!("Full after {} grains of sand.", sand_count);
        // print_terrain(&terrain);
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

fn add_wall(m: &mut Matrix<char>, wall: &Vec<(usize, usize)>) {
    let mut curr = wall[0];

    // Set the first location
    m.set(curr.0, curr.1, '#');

    for w in wall {
        while curr.0 != w.0 || curr.1 != w.1 {
            // println!("Adding wall starting at {}, {} to {}, {}", curr.0, curr.1, w.0, w.1);
            m.set(curr.0, curr.1, '#');
            if curr.0 < w.0 {
                curr.0 += 1;
            } else if curr.0 > w.0 {
                curr.0 -= 1;
            }

            if curr.1 < w.1 {
                curr.1 += 1;
            } else if curr.1 > w.1 {
                curr.1 -= 1;
            }
            m.set(curr.0, curr.1, '#');
        }
    }
}

// returns false if the sand rolled out the bottom
fn add_sand(m: &mut Matrix<char>, valve_x: usize) -> bool {
    let mut sand = (valve_x, 0);

    // println!("Adding sand");

    if m.get(sand.0, sand.1) != '.' {
        return false;
    }

    while sand.1 < m.y_size-1 {
        //println!("Current location: {}, {}", sand.0, sand.1);
        //println!("Options are {}{}{}",
        //         m.get(sand.0-1, sand.1+1),
        //         m.get(sand.0, sand.1+1),
        //         m.get(sand.0+1, sand.1+1)
        //         );

        if m.get(sand.0, sand.1+1) == '.' {
            sand.1 += 1;
        } else {
            if m.get(sand.0-1, sand.1+1) == '.' {
                sand.0 -= 1;
                sand.1 += 1;
            } else if sand.0+1 < m.x_size && m.get(sand.0+1, sand.1+1) == '.' {
                sand.0 += 1;
                sand.1 += 1;
            } else {
                m.set(sand.0, sand.1, 'o');
                return true;
            }
        }
    }

    return false;
}

// Find the right most column that is empty
fn find_left_bound(m: &Matrix<char>) -> usize {
    for x in 0..m.x_size {
        for y in 0..m.y_size - 1 {
            if m.get(x, y) != '.' {
                return x - 1;
            }
        }
    }
    return m.x_size;
}

fn print_terrain(m: &Matrix<char>) {
    let bound = find_left_bound(m);
    for y in 0..m.y_size {
        let mut line: String = "".to_string();
        for x in bound..m.x_size {
            line += m.get(x, y).to_string().as_str();
        }
        println!("{}", line);
    }
}

