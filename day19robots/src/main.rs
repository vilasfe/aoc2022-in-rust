use std::env;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::process;

pub mod blueprint;

use crate::blueprint::Blueprint;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing args: {err}");
        process::exit(1);
    });

    println!("Reading file {}", config.file_path);

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
            }
        }

        // Calculate time
        let max_time = 24;

        for t in 1..=max_time {
        }

        // Print results
        let mut high_score = 0;
        let mut best_blueprint = 0;
        for (b_idx, b) in blueprints.iter().enumerate() {
            // Reset even if tied bc the fitness function multiplies by index
           if b.high_score >= high_score {
               high_score = b.high_score;
               best_blueprint = b_idx;
           }
        }
        println!("The best blueprint was {} with a score of {} for a total of {}", b_idx, high_score, b_idx * high_score);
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
