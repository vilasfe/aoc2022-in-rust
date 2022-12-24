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

    let mut stack_lines: Vec<String> = Vec::new();
    let mut supply_stacks: SupplyStacks = SupplyStacks{ stacks: Vec::new() };
    let mut supply_stacks9001: SupplyStacks = SupplyStacks{ stacks: Vec::new() };

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                // Store lines until we get a blank one
                if l.is_empty() {
                    // init stacks
                    supply_stacks = SupplyStacks::build(&stack_lines).unwrap();
                    supply_stacks9001 = SupplyStacks::build(&stack_lines).unwrap();
                    supply_stacks.print();
                }
                // Now go process the move instructions
                else if l.starts_with("move") {
                    let tmp: Vec<&str> = l.split(' ').collect();
                    // println!("Move line: {:?}", tmp);
                    // println!("Moving {} from {} to {}", tmp[1].parse::<usize>().unwrap(), tmp[3].parse::<usize>().unwrap() - 1, tmp[5].parse::<usize>().unwrap() - 1);
                    supply_stacks.crane(tmp[1].parse::<usize>().unwrap(), tmp[3].parse::<usize>().unwrap() - 1, tmp[5].parse::<usize>().unwrap() - 1);
                    supply_stacks9001.crane9001(tmp[1].parse::<usize>().unwrap(), tmp[3].parse::<usize>().unwrap() - 1, tmp[5].parse::<usize>().unwrap() - 1);
                    // supply_stacks.print();
                }
                else {
                    stack_lines.push(l);
                }
            }
        }
        // Print results
        println!("Final stack conditions using crane 9000:");
        supply_stacks.print();
        println!("Final stack tops using crane 9000: {}", supply_stacks.stack_tops());
        println!("Final stack conditions using crane 9001:");
        supply_stacks9001.print();
        println!("Final stack tops using crane 9001: {}", supply_stacks9001.stack_tops());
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

struct SupplyStacks {
    stacks: Vec<Vec<String>>,
}

impl SupplyStacks {
    fn build(lines: &[String]) -> Result<SupplyStacks, &'static str> {
        if lines.is_empty() {
            return Err("No supply info to build stacks");
        }
        let i = lines.len() - 1;
        // The stack id is on the last line,
        // so get number of stacks and field width format there
        let stack_ids: Vec<_> = lines[i].split_whitespace().collect();
        let stack_widths: Vec<_> = stack_ids.iter().map(|s| s.len() + 2).collect();

        // Initialize the number of stacks with empty vectors
        let mut stacks: Vec<Vec<String>> = Vec::new();
        for _ in 0..stack_ids.len() {
            stacks.push(Vec::new());
        }

        for l in (0..i).rev() {
            let current_line = &lines[l];
            let mut start_pos = 0;
            let mut curr_stack = 0;
            for w in &stack_widths {
                let tmp_str: &String = &current_line[start_pos + 1..start_pos + w - 1].to_string();
                if ! tmp_str.trim().is_empty() {
                    stacks[curr_stack].push(tmp_str.to_string());
                }
                start_pos += w + 1;
                curr_stack += 1;
            }
        }

        Ok(SupplyStacks{ stacks: stacks })
    }

    fn print(&self) {
        let mut s_num = 1;
        for s in &self.stacks {
            println!("{}: {:?}", s_num, s);
            s_num += 1;
        }
    }

    fn crane(&mut self, quantity: usize, from: usize, to: usize) {
        for _ in 0..quantity {
            let tmp = self.stacks[from].pop().unwrap();
            self.stacks[to].push(tmp);
        }
    }

    fn crane9001(&mut self, quantity: usize, from: usize, to: usize) {
        let to_move = self.stacks[from].len() - quantity;
        let mut tmp = self.stacks[from].split_off(to_move);
        self.stacks[to].append(&mut tmp);
    }

    fn stack_tops(&self) -> String {
        let mut s: String = "".to_string();
        for v in &self.stacks {
            s += &v[v.len() - 1];
        }
        return s;
    }
}

