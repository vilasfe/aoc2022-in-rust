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

    let mut p = 0;
    let mut group_count = 0;
    let mut groups: Vec<ElfGroup> = Vec::new();
    let mut current_group = ElfGroup{ elves: Vec::new(), badge: ' ' };
    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                let k = Knapsack::build(&l).unwrap_or_else(|err| {
                    println!("Failed to build knapsack: {err}");
                    process::exit(1);
                });

                println!("common type: {:?} found in line: {}", k.common_type, l);
                // k.print();
                for c in &k.common_type {
                    p += priority(*c);
                }

                current_group.elves.push(k);
                group_count += 1;

                if group_count == 3 {
                    current_group.badge = current_group.find_badge().unwrap();
                    println!("Group badge: {}", current_group.badge);
                    groups.push(current_group);
                    current_group = ElfGroup{ elves: Vec::new(), badge: ' ' };
                    group_count = 0;
                }
            }
        }

        let mut p_badge = 0;
        for g in groups {
            p_badge += priority(g.badge);
        }

        // Print results
        println!("Total priority value: {}", p);
        println!("Badge priority value: {}", p_badge);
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

struct ElfGroup {
    elves: Vec<Knapsack>,
    badge: char,
}

impl ElfGroup {
    fn find_badge(&self) -> Result<char, &'static str> {
        if self.elves.len() != 3 {
            return Err("Elf groups should always be 3");
        }

        let total_union1: HashSet<_> = self.elves[0].compartment1.union(&self.elves[0].compartment2).collect();
        let total_union2: HashSet<_> = self.elves[1].compartment1.union(&self.elves[1].compartment2).collect();
        let total_union3: HashSet<_> = self.elves[2].compartment1.union(&self.elves[2].compartment2).collect();

        let common1: HashSet<_> = total_union1.intersection(&total_union2).cloned().collect();
        let common: HashSet<_> = common1.intersection(&total_union3).collect();

        if common.len() != 1 {
            return Err("Expected exactly one badge for the group");
        }

        let mut iter = common.iter();
        Ok(***iter.last().unwrap())
    }
}

struct Knapsack {
    compartment1: HashSet<char>,
    compartment2: HashSet<char>,
    common_type: HashSet<char>,
}

impl Knapsack {
    fn build(contents: &String) -> Result<Knapsack, &'static str> {
        let ln = contents.len();
        if ln % 2 != 0 {
            return Err("Contents required to be an even number");
        }
        let mut compartment1 = contents.to_string();
        let compartment2 = compartment1.split_off(ln / 2);

        let comp1_set: HashSet<char> = compartment1.chars().collect();
        let comp2_set: HashSet<char> = compartment2.chars().collect();
        let common_type: HashSet<char> = comp1_set.intersection(&comp2_set).cloned().collect();

        if common_type.is_empty() {
            return Err("Expected one mistake per knapsack");
        }

        if common_type.len() > 1 {
            return Err("More than one mistake in knapsack");
        }

        Ok(Knapsack {
            compartment1: comp1_set,
            compartment2: comp2_set,
            common_type: common_type, })
    }
    fn print(&self) {
        println!("compartment1: {:?}", self.compartment1);
        println!("compartment2: {:?}", self.compartment2);
        println!("common_type: {:?}", self.common_type);
    }
}

fn priority(c: char) -> u32 {
    let mut p: u32 = 1;
    if c.is_uppercase() {
        p += 26;
    }
    p += c.to_ascii_lowercase() as u32 - 'a' as u32;
    return p;
}
