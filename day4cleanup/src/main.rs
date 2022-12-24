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
        let mut contained_pairs = 0;
        let mut overlap_pairs = 0;
        for line in lines {
            if let Ok(l) = line {
                // Process line
                let v: Vec<&str> = l.split(',').collect();
                let elf1 = SectionAssign::build(v[0]).unwrap();
                let elf2 = SectionAssign::build(v[1]).unwrap();
                if elf1.contains(&elf2) || elf2.contains(&elf1) {
                    contained_pairs += 1;
                }
                if elf1.overlaps(&elf2) {
                    overlap_pairs += 1;
                }
            }
        }
        // Print results
        println!("Contained pairs: {}", contained_pairs);
        println!("Overlap pairs: {}", overlap_pairs);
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

struct SectionAssign {
    start: u32,
    end: u32,
}

impl SectionAssign {
    fn build(s: &str) -> Result<SectionAssign, &'static str> {
        let v: Vec<&str> = s.split('-').collect();
        if v.len() != 2 {
            return Err("Bad split on -");
        }
        let start = v[0].parse::<u32>().unwrap();
        let end = v[1].parse::<u32>().unwrap();
        Ok(SectionAssign{ start: start, end: end } )
    }

    fn contains(&self, right: &SectionAssign) -> bool {
        if self.start <= right.start && self.end >= right.end {
            return true;
        } else {
            return false;
        }
    }

    fn overlaps(&self, right: &SectionAssign) -> bool {
        if self.end < right.start {
            return false;
        } else if self.start > right.end {
            return false;
        } else {
            return true;
        }
    }
}

