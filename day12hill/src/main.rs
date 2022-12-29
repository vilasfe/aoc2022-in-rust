use std::cmp;
use std::env;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::process;

pub mod graph;
pub mod matrix;

use crate::matrix::Matrix;
use crate::graph::Graph;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing args: {err}");
        process::exit(1);
    });

    println!("Reading file {}", config.file_path);

    let mut terrain: Matrix<char> = Matrix::new();

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                terrain.add_row(l.chars().collect());
            }
        }
        // Do calculations
        let my_graph = build_graph_from_terrain(&terrain);

        let start_idx = terrain.find_idx(&'S').unwrap();
        let end_idx = terrain.find_idx(&'E').unwrap();

        let my_dist = my_graph.dijkstra(start_idx);

        // Print results
        if my_dist.contains_key(&end_idx) {
            println!("End is reachable in {}", my_dist.get(&end_idx).unwrap());
        } else {
            println!("End is not reachable");
        }

        let mut min_path = terrain.x_size * terrain.y_size;
        for s in terrain.find_all(&'a') {
            if my_graph.dijkstra(s).get(&end_idx).is_some() {
                min_path = cmp::min(min_path, *my_graph.dijkstra(s).get(&end_idx).unwrap());
            }
        }
        println!("Best start point has path length {}", min_path);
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

fn build_graph_from_terrain(t: &Matrix<char>) -> Graph<char> {
    let mut my_graph = Graph::new();
    let max_climb = 1;
    for y in 0..t.y_size {
        for x in 0..t.x_size {
            let curr_idx = my_graph.add_node(t.get(x, y));

            let mut height = t.get(x, y) as u32;
            if t.get(x,y) == 'S' {
                height = 'a' as u32;
            } else if t.get(x,y) == 'E' {
                height = 'z' as u32;
            }
            // Check left neighbor
            if x > 0 {
                let left_idx = t.get_idx(x-1, y);
                let mut new_height = t.get(x-1, y) as u32;
                if t.get(x-1,y) == 'S' {
                    new_height = 'a' as u32;
                } else if t.get(x-1,y) == 'E' {
                    new_height = 'z' as u32;
                }

                // println!("Checking {}: {}, {} vs {}: {}, {}", t.get_idx(x,y), t.get(x,y), height, left_idx, t.get(x-1, y), new_height);
                if height + max_climb >= new_height {
                    // println!("Attempting to connect {} to {}", curr_idx, left_idx);
                    my_graph.connect(curr_idx, left_idx);
                }
                if new_height + max_climb >= height {
                    // println!("Attempting to connect {} to {}", left_idx, curr_idx);
                    my_graph.connect(left_idx, curr_idx);
                }
            }

            // Check right neighbor (not really bc we are building online)
            // if x < t.x_size - 1 && height + max_climb <= t.get(x+1, y) as u32 {
            //      my_graph.connect(curr_idx, t.get_idx(x+1, y));
            // }

            // Check top neighbor
            if y > 0 {
                let top_idx = t.get_idx(x, y-1);
                let mut new_height = t.get(x, y-1) as u32;
                if t.get(x,y-1) == 'S' {
                    new_height = 'a' as u32;
                } else if t.get(x,y-1) == 'E' {
                    new_height = 'z' as u32;
                }

                if height + max_climb >= new_height {
                    my_graph.connect(curr_idx, top_idx);
                }
                if new_height + max_climb >= height {
                    my_graph.connect(top_idx, curr_idx);
                }
            }

            // Check bottom neighbor (not really bc we are building online)
            // if x < t.y_size - 1 && height + max_climb <= t.get(x, y+1) as u32 {
            // }
        }
    }
    return my_graph;
}

