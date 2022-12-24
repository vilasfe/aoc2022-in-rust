use std::collections::HashSet;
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

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                println!("Packet start: {}", packet_start_pos(&l).unwrap());
                println!("Message start: {}", message_start_pos(&l).unwrap());
            }
        }
        // Print results
        // println!("Hello, world!");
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

fn is_unique(s: &str) -> bool {
    let my_set: HashSet<char> = s.chars().collect();

    return s.len() == my_set.len();
}

fn packet_start_pos(s: &String) -> Option<usize> {
    if s.len() < 4 {
        return None;
    }

    for i in 4..s.len() {
        if is_unique(&s[i-4..i]) {
            return Some(i);
        }
    }
    return None;
}

fn message_start_pos(s: &String) -> Option<usize> {
    if s.len() < 14 {
        return None;
    }

    for i in 14..s.len() {
        if is_unique(&s[i-14..i]) {
            return Some(i);
        }
    }
    return None;
}

