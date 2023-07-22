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
                if let Ok(num) = split_l[1].parse::<i64>() {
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
                let mut l_val: Option<i64> = None;
                let mut r_val: Option<i64> = None;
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

        // Now go get the path from "root" to "humn"
        monkey_list[root_node].opcode = Some("=".to_string());
        let path_to_humn = find_path_to_node(&"humn".to_string(), &monkey_list, root_node);
        if path_to_humn.is_some() {
            println!("Path to humn: {:?}", &path_to_humn.as_ref().unwrap());
            let mut rev_path: Vec<usize> = path_to_humn.unwrap();
            rev_path.reverse();
            println!("Path reversed: {:?}", &rev_path);
            println!("Human says: {}", calc_adjustment(&rev_path, &monkey_list));
        } else {
            println!("NO PATH FOUND");
        }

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
    value: Option<i64>,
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

fn find_path_to_node(name: &String, node_list: &Vec<Monkey>, start_node: usize) -> Option<Vec<usize>> {
    if &node_list[start_node].name == name {
        return Some(vec![start_node]);
    }

    if node_list[start_node].left_monkey_name.is_some() {
        if let Some(mut vec) = find_path_to_node(name, node_list, find_node_by_name(node_list[start_node].left_monkey_name.as_ref().unwrap(), node_list)) {
            vec.push(start_node);
            return Some(vec);
        }
    }

    if node_list[start_node].right_monkey_name.is_some() {
        if let Some(mut vec) = find_path_to_node(name, node_list, find_node_by_name(node_list[start_node].right_monkey_name.as_ref().unwrap(), node_list)) {
            vec.push(start_node);
            return Some(vec);
        }
    }

    return None
}

// Start this one with the root node in the path
fn calc_adjustment(path: &Vec<usize>, node_list: &Vec<Monkey>) -> i64 {
    let mut correct_value: i64 = 0;
    for (p_idx, p) in path.iter().enumerate() {
        // are we left or right?
        println!("At idx {}", p_idx);
        if p_idx == path.len() - 1 {
            return correct_value;
        }
        println!("Looking for child {}", &node_list[path[p_idx + 1]].name);
        if node_list[*p].left_monkey_name.is_some() && &node_list[path[p_idx + 1]].name == node_list[*p].left_monkey_name.as_ref().unwrap() {
            println!("Going Left to {}", &node_list[path[p_idx + 1]].name);
            let right_idx = find_node_by_name(node_list[*p].right_monkey_name.as_ref().unwrap(), node_list);
            let right_val = node_list[right_idx].value.unwrap();
            if "+" == node_list[*p].opcode.as_ref().unwrap() {
                correct_value -= right_val;
            } else if "-" == node_list[*p].opcode.as_ref().unwrap() {
                // val = L - R (from opcode)
                correct_value += right_val;
            } else if "*" == node_list[*p].opcode.as_ref().unwrap() {
                correct_value /= right_val;
            } else if "/" == node_list[*p].opcode.as_ref().unwrap() {
                // val = L / R (from opcode)
                correct_value *= right_val;
            } else if "=" == node_list[*p].opcode.as_ref().unwrap() {
                correct_value = right_val;
            } else {
                todo!("Left opcode {}", node_list[*p].opcode.as_ref().unwrap());
            }
        } else if node_list[*p].right_monkey_name.is_some() && &node_list[path[p_idx + 1]].name == node_list[*p].right_monkey_name.as_ref().unwrap() {
            println!("Going Right to {}", &node_list[path[p_idx + 1]].name);
            let left_idx = find_node_by_name(node_list[*p].left_monkey_name.as_ref().unwrap(), node_list);
            let left_val = node_list[left_idx].value.unwrap();
            if "+" == node_list[*p].opcode.as_ref().unwrap() {
                correct_value -= left_val;
            } else if "-" == node_list[*p].opcode.as_ref().unwrap() {
                // val = L - R (from opcode)
                // So R = L - new
                correct_value = left_val - correct_value; // TODO: This probably isn't right
            } else if "*" == node_list[*p].opcode.as_ref().unwrap() {
                correct_value /= left_val;
            } else {
                todo!("Right opcode {}", node_list[*p].opcode.as_ref().unwrap());
            }
        } else {
            println!("No children");
        }
    }
    return correct_value;
}
