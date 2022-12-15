// create a mapping of index to total cals
// find the index with the max (maybe a running total)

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

    let mut vec = Vec::new();
    let mut current_index: i32 = 0;
    let mut current_value: i32 = 0;

    println!("Reading file {}", config.file_path);

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                if l.len() == 0 {
                    println!("Found blank line");
                    vec.push(Elf { index: current_index as u32, calories: current_value as u32} );
                    current_value = 0;
                    current_index = current_index + 1;
                } else {
                    // println!("{}", l);
                    let line_int = l.parse::<i32>().unwrap();
                    current_value = current_value + line_int;
                }
            }
        }
        vec.sort_by_key(|v| v.calories);
        vec.reverse();
        let total = vec[0].calories + vec[1].calories + vec[2].calories;
        println!("Best value: {}, Best index: {}", vec[0].calories, vec[0].index);
        println!("Top 3 total: {total}");
    }
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

struct Elf {
    index: u32,
    calories: u32,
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
