use std::collections::HashMap;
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

    let cost_map = HashMap::from([
                                 ("noop", 1),
                                 ("addx", 2),
    ]);

    let mut register_x: i32 = 1;
    let mut current_cycle: usize = 0;
    let mut total_strength: i32 = 0;
    let mut to_print = "".to_string();

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                let split_l: Vec<String> = l.split(' ').map(|s| s.to_string()).collect();
                match split_l[0].as_str() {
                    "noop" => {
                        for _ in 0..*cost_map.get(split_l[0].as_str()).unwrap() {
                            current_cycle += 1;
                            if (register_x - to_print.len() as i32).abs() <= 1 {
                                to_print += ".";
                            } else {
                                to_print += "#";
                            }
                            if current_cycle % 40 == 0 {
                                println!("{}", to_print);
                                to_print = "".to_string();
                            }

                            total_strength += check_signal_strength(current_cycle, register_x);
                        }
                    },
                    "addx" => {
                        for _ in 0..*cost_map.get(split_l[0].as_str()).unwrap() {
                            current_cycle += 1;
                            if (register_x - to_print.len() as i32).abs() <= 1 {
                                to_print += ".";
                            } else {
                                to_print += "#";
                            }
                            if current_cycle % 40 == 0 {
                                println!("{}", to_print);
                                to_print = "".to_string();
                            }

                            total_strength += check_signal_strength(current_cycle, register_x);
                        }
                        register_x += split_l[1].parse::<i32>().unwrap();
                    },
                    _ => println!("Unknown input"),
                }
            }
        }
        // Print results
        println!("Final X was {} after {} cycles.", register_x, current_cycle);
        println!("Total strength was {}.", total_strength);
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

fn check_signal_strength(cycle: usize, x: i32) -> i32 {
    if cycle >= 20 && (cycle - 20) % 40 == 0 {
        // println!("Cycle {} has value {}.", cycle, x);
        return cycle as i32 * x;
    }
    return 0;
}

