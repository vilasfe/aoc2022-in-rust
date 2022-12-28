use std::collections::VecDeque;
use std::env;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::process;

use dyn_clone::DynClone;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing args: {err}");
        process::exit(1);
    });

    println!("Reading file {}", config.file_path);

    let mut monkeys: Vec<Monkey> = Vec::new();
    let mut m = Monkey::new();
    let mut modulo_val = 1;

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                let split_l: Vec<String> = l.split_whitespace().map(|s| s.to_string()).collect();
                if l.starts_with("Monkey") {
                    // Build monkey
                    m = Monkey::new();
                } else if l.starts_with("  Starting items:") {
                    for i in 2..split_l.len() {
                        let split_num: Vec<String> = split_l[i].split(',').map(|s| s.to_string()).collect();
                        m.items.push_back(split_num[0].parse::<usize>().unwrap());
                    }
                } else if l.starts_with("  Operation:") {
                    // figure out what operations we have to support
                    if split_l[4] == "+" {
                        let adder = split_l[5].parse::<usize>().unwrap();
                        m.operation = Some(Box::new(AddTo{ addend: adder }));
                    } else if split_l[4] == "*" {
                        if split_l[5] == "old" {
                            m.operation = Some(Box::new(Square {}));
                        } else {
                            let mult = split_l[5].parse::<usize>().unwrap();
                            m.operation = Some(Box::new(MultiplyBy{ multiplier: mult }));
                        }
                    } else {
                        println!("Unknown inspection operation type");
                    }
                } else if l.starts_with("  Test:") {
                    match split_l[1].as_str() {
                        "Divisible" | "divisible" => {
                            let denom = split_l[3].parse::<usize>().unwrap();
                            modulo_val *= lcm(modulo_val, denom);
                            m.test = Some(Box::new(DivisibleBy{
                                denom: denom,
                                pass: 0,
                                fail: 0
                            }));
                        }
                        _ => println!("Unknown test type: {}", split_l[1]),
                    }
                } else if l.starts_with("    If true:") {
                    let tgt = split_l[5].parse::<usize>().unwrap();
                    m.test.as_mut().map(|t| t.set_success_monkey(tgt));
                } else if l.starts_with("    If false:") {
                    let tgt = split_l[5].parse::<usize>().unwrap();
                    m.test.as_mut().map(|t| t.set_failure_monkey(tgt));
                } else if l.is_empty() {
                    // Add monkey to list
                    monkeys.push(m);
                    m = Monkey::new();
                }
            }
        }
        // Remember the last monkey
        monkeys.push(m);

        let mut num_rounds = 20;

        // Prep for second problem
        for monkey in monkeys.iter_mut() {
            monkey.inspection_reduction_factor = 1;
        }
        num_rounds = 10000;

        // Print results
        for r in 0..num_rounds {
            do_round(&mut monkeys, r, modulo_val);
        }

        let mut top_monkeys: Vec<(usize, usize)> = Vec::new();
        for (i, monkey) in monkeys.iter().enumerate() {
            println!("Monkey {} inspected items {} times.", i, monkey.total_inspections);
            top_monkeys.push((i, monkey.total_inspections));
        }
        top_monkeys.sort_by(|a, b| a.1.cmp(&b.1));
        top_monkeys.reverse();
        println!("Multiple of top 2 monkeys is {}", top_monkeys[0].1 * top_monkeys[1].1);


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

trait MonkeyMath: DynClone {
    fn inspect_item(&self, item: usize) -> usize;
}

dyn_clone::clone_trait_object!(MonkeyMath);

#[derive(Clone)]
struct MultiplyBy {
    multiplier: usize,
}

impl MonkeyMath for MultiplyBy {
    fn inspect_item(&self, item: usize) -> usize {
        println!("    Worry level is multiplied by {} to {}.", self.multiplier, item * self.multiplier);
        return item * self.multiplier;
    }
}

#[derive(Clone)]
struct Square {
}

impl MonkeyMath for Square {
    fn inspect_item(&self, item: usize) -> usize {
        println!("    Worry level is multiplied by itself to {}.", item * item);
        return item * item;
    }
}

#[derive(Clone)]
struct AddTo {
    addend: usize,
}

impl MonkeyMath for AddTo {
    fn inspect_item(&self, item: usize) -> usize {
        println!("    Worry level increases by {} to {}.", self.addend, item + self.addend);
        return item + self.addend;
    }
}

trait MonkeyTest: DynClone {
    fn test_item(&self, item: usize) -> bool;
    fn success_monkey(&self) -> usize;
    fn failure_monkey(&self) -> usize;
    fn set_success_monkey(&mut self, target: usize);
    fn set_failure_monkey(&mut self, target: usize);
    fn throw_to_monkey(&self, item: usize) -> usize {
        if self.test_item(item) {
            println!("    Item with worry level {} is thrown to monkey {}.", item, self.success_monkey());
            return self.success_monkey();
        } else {
            println!("    Item with worry level {} is thrown to monkey {}.", item, self.failure_monkey());
            return self.failure_monkey();
        }
    }
}

dyn_clone::clone_trait_object!(MonkeyTest);

#[derive(Clone)]
struct DivisibleBy {
    denom: usize,
    pass: usize,
    fail: usize,
}

impl MonkeyTest for DivisibleBy {
    fn test_item(&self, item: usize) -> bool {
        return 0 == item % self.denom;
    }
    fn success_monkey(&self) -> usize {
        return self.pass;
    }
    fn failure_monkey(&self) -> usize {
        return self.fail;
    }
    fn set_success_monkey(&mut self, target: usize) {
        self.pass = target;
    }
    fn set_failure_monkey(&mut self, target: usize) {
        self.fail = target;
    }
}

#[derive(Clone)]
struct Monkey {
    items: VecDeque<usize>,
    operation: Option<Box<dyn MonkeyMath>>,
    test: Option<Box<dyn MonkeyTest>>,
    total_inspections: usize,
    inspection_reduction_factor: usize,
}

impl Monkey {
    fn new() -> Monkey {
        let m = Monkey{
            items: VecDeque::new(),
            operation: None,
            test: None,
            total_inspections: 0,
            inspection_reduction_factor: 3,
        };
        return m;
    }

    fn inspect(&mut self, item: usize) -> usize {
        println!("  Monkey inspects an item with a worry level of {}", item);
        self.total_inspections += 1;
        return self.operation.as_ref().expect("Uninitialized operation").inspect_item(item);
    }

    fn finish_inspection(&self, item: usize) -> usize {
        println!("    Monkey gets bored with item. Worry level is divided by {} to {}.", self.inspection_reduction_factor, item / self.inspection_reduction_factor);
        return item / self.inspection_reduction_factor;
    }

    fn throw_item(&self, item: usize) -> usize {
        return self.test.as_ref().expect("Uninitialized test").throw_to_monkey(item);
    }

    fn catch_item(&mut self, item: usize) {
        self.items.push_back(item);
    }
}

fn take_turn(players: &mut Vec<Monkey>, current: usize, modulo_val: usize) {
    println!("Monkey {}:", current);
    while ! players[current].items.is_empty() {
        let mut item = players[current].items.pop_front().expect("No more items");
        item = players[current].inspect(item);
        item = players[current].finish_inspection(item);
        let tgt = players[current].throw_item(item);
        let new_item = item % modulo_val; // + modulo_val;
        players[tgt].catch_item(new_item);
    }
}

fn do_round(players: &mut Vec<Monkey>, round_num: usize, modulo_val: usize) {
    for p in 0..players.len() {
        take_turn(players, p, modulo_val);
    }

    println!("After round {}, the monkeys are holding items with these worry levels:", round_num);
    for p in 0..players.len() {
        println!("Monkey {}: {:?}", p, players[p].items);
    }
}

fn gcd(a: usize, b: usize) -> usize {
    // Euclid'a algo
    let mut mut_a = a;
    let mut mut_b = b;

    while mut_b != 0 {
        let tmp = mut_b;
        mut_b = mut_a % mut_b;
        mut_a = tmp;
    }
    return a;
}

fn lcm(a: usize, b: usize) -> usize {
    return (a * b) / gcd(a, b);
}

