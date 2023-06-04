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

    let mut mixed: Vec<i64> = Vec::new();
    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                mixed.push(l.parse::<i64>().unwrap());
            }
        }
        // println!("Mixed sequence: {:?}", mixed);

        let mut order: Vec<usize> = Vec::new();
        for (m_idx, _) in mixed.iter().enumerate() {
            order.push(m_idx);
        }

        // Part 1
        // let decryption_key = 1;
        // let rounds = 1;
        // Part 2
        let decryption_key = 811589153;
        let rounds = 10;

        mixed = mixed.iter().map(|m| m * decryption_key).collect();

        for r in 0..rounds {
            mixing_round(&mut mixed, &mut order);
            println!("Finished mixing round {}", r);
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
        for counter in vec![1000,2000,3000].iter() {
            let counter_idx = (zero_idx + counter) % mixed.len();
            println!("step {} has index {} and value {}", counter, counter_idx, mixed[counter_idx]);
            result += mixed[counter_idx];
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

fn mixing_round(code: &mut Vec<i64>, next: &mut Vec<usize>) {
    let mut m_idx = 0;

    for _ in 0..code.len() {
        // find where m_idx is in the next vector
        let mut to_mix_idx: usize = 0;
        for (o_idx, o) in next.iter().enumerate() {
            if o == &m_idx {
                to_mix_idx = o_idx;
                break;
            }
        }

        // "mix" the value in the direction of the sign
        let slots_to_move = calc_slots_to_move(to_mix_idx, code);

        if slots_to_move > 0 {
            let mut moving_idx = to_mix_idx;
            for _ in 0..slots_to_move {
                swap_right(moving_idx, code, next);
                moving_idx += 1;
            }
        } else {
            let mut moving_idx = to_mix_idx;
            for _ in (0..-slots_to_move).rev() {
                swap_left(moving_idx, code, next);
                moving_idx -= 1;
            }
        }

        // println!("Mixed sequence: {:?}", code);

        // goto the next element to mix
        m_idx += 1;
        if m_idx >= code.len() {
            m_idx = 0;
        }
    }
}

fn calc_slots_to_move(val_idx: usize, code: &Vec<i64>) -> i64 {
    let mut slots_to_move = code[val_idx] + val_idx as i64;
    // println!("slots_to_move: {}", slots_to_move);
    slots_to_move = slots_to_move % (code.len() as i64 - 1);
    while slots_to_move < 0 {
        slots_to_move = code.len() as i64 + slots_to_move - 1;
    }
    while slots_to_move > code.len().try_into().unwrap() {
        slots_to_move -= code.len() as i64 - 1;
    }
    if slots_to_move == 0 {
        slots_to_move = code.len() as i64 - 1;
    }
    // println!("Moving {} to slot {}", code[val_idx], slots_to_move);

    slots_to_move = slots_to_move - val_idx as i64;

    // println!("Moving {} by {} slots", code[val_idx], slots_to_move);
    return slots_to_move;
}

fn swap_left(pos: usize, code: &mut Vec<i64>, next: &mut Vec<usize>) {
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


fn swap_right(pos: usize, code: &mut Vec<i64>, next: &mut Vec<usize>) {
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
