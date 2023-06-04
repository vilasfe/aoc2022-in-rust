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

    let mut mixed: Vec<i32> = Vec::new();
    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                mixed.push(l.parse::<i32>().unwrap());
            }
        }
        println!("Mixed sequence: {:?}", mixed);

        let mut order: Vec<usize> = Vec::new();
        for (m_idx, _) in mixed.iter().enumerate() {
            order.push(m_idx);
        }

        let mut m_idx = 0;

        for _ in 0..mixed.len() {
            // find where m_idx is in the order vector
            let mut to_mix_idx: usize = 0;
            for (o_idx, o) in order.iter().enumerate() {
                if o == &m_idx {
                    to_mix_idx = o_idx;
                    break;
                }
            }

            // "mix" the value in the direction of the sign
            let mut slots_to_move = mixed[to_mix_idx] + to_mix_idx as i32;
            while slots_to_move < 0 {
                slots_to_move = mixed.len() as i32 + slots_to_move - 1;
            }
            while slots_to_move > mixed.len().try_into().unwrap() {
                slots_to_move -= mixed.len() as i32 - 1;
            }
            if slots_to_move == 0 {
                slots_to_move = mixed.len() as i32 - 1;
            }
            println!("Moving {} to slot {}", mixed[to_mix_idx], slots_to_move);

            slots_to_move = slots_to_move - to_mix_idx as i32;

            println!("Moving {} by {} slots", mixed[to_mix_idx], slots_to_move);

            if slots_to_move > 0 {
                let mut moving_idx = to_mix_idx;
                for _ in 0..slots_to_move {
                    swap_right(moving_idx, &mut mixed, &mut order);
                    moving_idx += 1;
                }
            } else {
                let mut moving_idx = to_mix_idx;
                for _ in (0..-slots_to_move).rev() {
                    swap_left(moving_idx, &mut mixed, &mut order);
                    moving_idx -= 1;
                }
            }

            println!("Mixed sequence: {:?}", mixed);

            // goto the next element to mix
            m_idx += 1;
            if m_idx >= mixed.len() {
                m_idx = 0;
            }
        }
        // now loop around until we find a 0
        let mut zero_idx = 0;
        for (m_idx, m) in mixed.iter().enumerate() {
            if *m == 0 {
                zero_idx = m_idx;
                break;
            }
        }
        // time to start looping
        let mut result = 0;
        let mut counter = 0;
        let mut counter_idx = zero_idx;
        while counter <= 3000 {
            if counter == 1000 || counter == 2000 || counter == 3000 {
                println!("step {} has index {} and value {}", counter, counter_idx, mixed[counter_idx]);
                result += mixed[counter_idx];
            }
            counter += 1;
            counter_idx += 1;
            if counter_idx >= mixed.len() {
                counter_idx = 0;
            }
        }
        println!("Step 1 result: {}", result);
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

fn swap_left(pos: usize, code: &mut Vec<i32>, next: &mut Vec<usize>) {
    let other: usize;
    if pos == 0 {
        other = code.len() - 1;
    } else {
        other = pos - 1;
    }
    let tmp_code = code[other];
    code[other] = code[pos];
    code[pos] = tmp_code;

    let tmp_next = next[other];
    next[other] = next[pos];
    next[pos] = tmp_next;
}


fn swap_right(pos: usize, code: &mut Vec<i32>, next: &mut Vec<usize>) {
    let other: usize;
    if pos == code.len() - 1 {
        other = 0;
    } else {
        other = pos + 1;
    }
    let tmp_code = code[other];
    code[other] = code[pos];
    code[pos] = tmp_code;

    let tmp_next = next[other];
    next[other] = next[pos];
    next[pos] = tmp_next;
}
