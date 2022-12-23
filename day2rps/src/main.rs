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

    // let mut vec = Vec::new();

    // Scoring per round:
    // shape + outcome
    // shape = 1 for Rock, 2 for Paper, 3 for Scissors
    // outcome = 0 for loss, 3 for draw, 6 for win

    println!("Reading file {}", config.file_path);

    let mut score = 0;
    let mut decoded_score = 0;

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                let v: Vec<&str> = l.split(' ').collect();
                score += score_play(v[1]).unwrap();
                score += score_outcome(v[0], v[1]).unwrap();
                let decoded = decode_strat(v[0], v[1]).unwrap();
                decoded_score += score_play(&decoded).unwrap();
                decoded_score += score_outcome(v[0], &decoded).unwrap();
            }
        }
        // Print results
        println!("Strategy score: {}", score);
        println!("Decoded Strategy score: {}", decoded_score);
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

fn decode_strat(input: &str, strat: &str) -> Result<String, &'static str> {
    // Strategy:
    // X = should lose
    // Y = should draw
    // Z = should win

    // Inputs:
    // A = Rock
    // B = Paper
    // C = Scissors

    // Play:
    // X = Rock
    // Y = Paper
    // Z = Scissors
    if input == "A" {
        if strat == "X" {
            Ok("Z".to_string())
        } else if strat == "Y" {
            Ok("X".to_string())
        } else if strat == "Z" {
            Ok("Y".to_string())
        } else {
            return Err("Unknown strat");
        }
    } else if input == "B" {
        if strat == "X" {
            Ok("X".to_string())
        } else if strat == "Y" {
            Ok("Y".to_string())
        } else if strat == "Z" {
            Ok("Z".to_string())
        } else {
            return Err("Unknown strat");
        }
    } else if input == "C" {
        if strat == "X" {
            Ok("Y".to_string())
        } else if strat == "Y" {
            Ok("Z".to_string())
        } else if strat == "Z" {
            Ok("X".to_string())
        } else {
            return Err("Unknown strat");
        }
    } else {
        return Err("Unknown input");
    }
}

fn score_play(strat: &str) -> Result<i32, &'static str> {
    if strat == "X" {
        Ok(1)
    } else if strat == "Y" {
        Ok(2)
    } else if strat == "Z" {
        Ok(3)
    } else {
        return Err("Unknown strat");
    }
}

fn score_outcome(input: &str, strat: &str) -> Result<i32, &'static str> {
    // Inputs:
    // A = Rock
    // B = Paper
    // C = Scissors

    // Strategy:
    // X = Rock
    // Y = Paper
    // Z = Scissors
    if input == "A" {
        if strat == "X" {
            Ok(3)
        } else if strat == "Y" {
            Ok(6)
        } else if strat == "Z" {
            Ok(0)
        } else {
            return Err("Unknown strat");
        }
    } else if input == "B" {
        if strat == "X" {
            Ok(0)
        } else if strat == "Y" {
            Ok(3)
        } else if strat == "Z" {
            Ok(6)
        } else {
            return Err("Unknown strat");
        }
    } else if input == "C" {
        if strat == "X" {
            Ok(6)
        } else if strat == "Y" {
            Ok(0)
        } else if strat == "Z" {
            Ok(3)
        } else {
            return Err("Unknown strat");
        }
    } else {
        return Err("Unknown input");
    }
}

