use std::cmp::Ordering;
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

    let mut line1: Option<String> = None;
    let mut line2: Option<String> = None;

    let mut to_process: Vec<(String,String)> = Vec::new();
    let mut in_order: usize = 0;
    let mut order_sum: usize = 0;
    let mut single_lines: Vec<String> = Vec::new();

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                if line1.is_none() {
                    line1 = Some(l.as_str().to_string());
                    single_lines.push(l);
                } else if line2.is_none() {
                    line2 = Some(l.as_str().to_string());
                    single_lines.push(l);
                } else if l.is_empty() {
                    let pair = (line1.unwrap(), line2.unwrap());
                    if is_correct_order(&pair) {
                        in_order += 1;
                        println!("In order");
                    } else {
                        println!("Out of order");
                    }
                    to_process.push(pair);
                    line1 = None;
                    line2 = None;
                }
            }
        }

        // Remember the last pair
        if line1.is_some() && line2.is_some() {
            to_process.push((line1.unwrap(), line2.unwrap()));
        }

        // Add the 2 divider packets for part 2
        single_lines.push("[[2]]".to_string());
        single_lines.push("[[6]]".to_string());

        single_lines.sort_by(|a, b| parse_packet(a).cmp(&parse_packet(b)));

        // Print results
        println!("Out of {} pairs, {} were in order", to_process.len(), in_order);
        for (i, p) in to_process.iter().enumerate() {
            if is_correct_order(&p) {
                println!("i+1 = {}", i+1);
                order_sum += i+1;
            }
        }
        println!("The sum of indices of pairs in order is {}", order_sum);

        let mut divider_prod = 1;
        for (i, v) in single_lines.iter().enumerate() {
            if v == "[[2]]" || v == "[[6]]" {
                divider_prod *= i+1;
            }
        }
        println!("The divider index product is {}", divider_prod);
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

fn is_correct_order(pair: &(String,String)) -> bool {
    let parsed1 = parse_packet(&pair.0);
    let parsed2 = parse_packet(&pair.1);

    // println!("- Compare {:?} vs {:?}", parsed1, parsed2);
    return parsed1 < parsed2;
}

#[derive(Eq, PartialEq, Debug)]
enum ParseItem {
    Vector(Vec<ParseItem>),
    Scalar(u32),
}

impl PartialOrd for ParseItem {
    fn partial_cmp(&self, other: &ParseItem) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ParseItem {
    fn cmp (&self, other: &ParseItem) -> Ordering {
        match (self, other) {
            (Self::Scalar(a), Self::Scalar(b)) => {
                return a.cmp(b);
            }
            (Self::Scalar(a), Self::Vector(b)) => {
                return vec![Self::Scalar(*a)].cmp(b);
            }
            (Self::Vector(a), Self::Scalar(b)) => {
                return a.cmp(&vec![ParseItem::Scalar(*b)]);
            }
            (Self::Vector(a), Self::Vector(b)) => {
                return a.cmp(b);
            }
        }
    }
}

impl ParseItem {
    fn is_scalar(&self) -> bool {
        matches!(*self, ParseItem::Scalar(_))
    }

    fn is_vector(&self) -> bool {
        return ! self.is_scalar();
    }
}

fn parse_packet(s: &String) -> ParseItem {
    let chars: Vec<_> = s.chars().collect();
    let (packet, _) = parse_list(&chars);
    packet
}

fn parse_num(list: &[char]) -> (ParseItem, &[char]) {
    // find the index where the first number ends
    let mut i = 0;
    while i < list.len() && list[i].is_ascii_digit() {
        i += 1;
    }

    // parse the number
    // uses math to concatenate numbers instead of turning them into a string first to parse that
    let mut num = 0;
    let mut offset = 1;
    for c in list[..i].iter().rev() {
        num += (*c as u32 - '0' as u32) * offset;
        offset *= 10;
    }

    // return the number and the rest of the packet
    (ParseItem::Scalar(num), &list[i..])
}

fn parse_list(list: &[char]) -> (ParseItem, &[char]) {
    // start by removing the starting [ of the passed in list
    // at the end of this function, we remove the ending ] of the passed in list
    let mut list = &list[1..];
    let mut packets = Vec::new();

    loop {
        match list[0] {
            // list ended, break the loop
            ']' => break,
            // skip over ,
            ',' => list = &list[1..],
            // beginning of new list, time for recursion to parse the inner list
            '[' => {
                let (packet, rest) = parse_list(list);
                packets.push(packet);
                list = rest;
            }
            // beginning of a number
            _ => {
                let (n, rest) = parse_num(list);
                packets.push(n);
                list = rest;
            }
        }
    }

    // return the parsed list and the remaining characters minus the ] that terminates the list this function just parsed
    (ParseItem::Vector(packets), &list[1..])
}

