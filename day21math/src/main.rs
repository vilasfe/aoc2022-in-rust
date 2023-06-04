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
        let mut monkey_list: Vec<Monkey> = Vec::new();
        for line in lines {
            if let Ok(l) = line {
                // Process line
                let split_l: Vec<String> = l.split(": ").map(|s| s.to_string()).collect();
                let mut my_monkey = Monkey::new(split_l[0].to_string());
                if let Ok(num) = split_l[1].parse::<u64>() {
                    my_monkey.value = Some(num);
                } else {
                    let split_value: Vec<String> = split_l[1].split(' ').map(|s| s.to_string()).collect();
                    my_monkey.left_monkey_name = Some(split_value[0].to_string());
                    my_monkey.opcode = Some(split_value[1].to_string());
                    my_monkey.right_monkey_name = Some(split_value[2].to_string());
                }
                monkey_list.push(my_monkey);
            }
        }
        println!("Processing monkey math");
        // find the root node
        let root_node = find_node_by_name(&"root".to_string(), &monkey_list);

        // run a post-visit DFS graph traversal on the tree of monkeys
        let mut search_stack: Vec<usize> = Vec::new();
        search_stack.push(root_node);

        while search_stack.len() > 0 {
            let m = search_stack[search_stack.len() - 1];
            if monkey_list[m].value.is_none() {
                let mut l_val: Option<u64> = None;
                let mut r_val: Option<u64> = None;
                if monkey_list[m].left_monkey_name.is_some() {
                    let l = find_node_by_name(monkey_list[m].left_monkey_name.as_ref().unwrap(), &monkey_list);
                    if monkey_list[l].value.is_none() {
                        search_stack.push(l);
                     } else {
                         l_val = monkey_list[l].value;
                     }
                }
                if monkey_list[m].right_monkey_name.is_some() {
                    let r = find_node_by_name(monkey_list[m].right_monkey_name.as_ref().unwrap(), &monkey_list);
                    if monkey_list[r].value.is_none() {
                         search_stack.push(r);
                    } else {
                        r_val = monkey_list[r].value;
                    }
                }
                if l_val.is_some() && r_val.is_some() {
                    if "+" == monkey_list[m].opcode.as_ref().unwrap() {
                        monkey_list[m].value = Some(l_val.unwrap() + r_val.unwrap());
                    } else if "-" == monkey_list[m].opcode.as_ref().unwrap() {
                        monkey_list[m].value = Some(l_val.unwrap() - r_val.unwrap());
                    } else if "*" == monkey_list[m].opcode.as_ref().unwrap() {
                        monkey_list[m].value = Some(l_val.unwrap() * r_val.unwrap());
                    } else if "/" == monkey_list[m].opcode.as_ref().unwrap() {
                        monkey_list[m].value = Some(l_val.unwrap() / r_val.unwrap());
                    } else {
                        println!("Unknown opcode");
                    }
                }
            } else {
                search_stack.pop();
            }
        }

        println!("Root node: {:?}", monkey_list[root_node]);
        println!("Total value: {}", monkey_list[root_node].value.unwrap());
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

#[derive(Debug)]
struct Monkey {
    name: String,
    value: Option<u64>,
    left_monkey_name: Option<String>,
    right_monkey_name: Option<String>,
    opcode: Option<String>,
}

impl Monkey {
    fn new(name: String) -> Monkey {
        let new_monkey = Monkey {
            name: name,
            value: None,
            left_monkey_name: None,
            right_monkey_name: None,
            opcode: None
        };
        return new_monkey;
    }
}

fn find_node_by_name(name: &String, node_list: &Vec<Monkey>) -> usize {
    for (i_iter, i) in node_list.iter().enumerate() {
        if i.name.as_str() == name {
            return i_iter;
        }
    }
    return 0;
}
