use std::env;
use std::fmt;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::process;

pub mod graph;

use crate::graph::{FloydWarshallResult, Graph};

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing args: {err}");
        process::exit(1);
    });

    println!("Reading file {}", config.file_path);

    let mut cave_map: Graph<Valve> = Graph::new();

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                let split_l: Vec<String> = l.split(' ').map(|s| s.to_string()).collect();
                // println!("Parsing flow for {} as {}", split_l[1], split_l[4][5..split_l[4].len()-1].to_string());
                let rate = split_l[4][5..split_l[4].len()-1].parse::<u32>().unwrap();
                let new_node_idx = cave_map.add_node(Valve{name: split_l[1].as_str().to_string(), flow_rate: rate, is_open: false});

                for n in &split_l[9..split_l.len()] {
                    let n_name: Vec<String> = n.split(',').map(|s| s.to_string()).collect();
                    let tgt = find_node_by_name(&cave_map, &n_name[0]);
                    if tgt.is_some() {
                        cave_map.connect(new_node_idx, tgt.unwrap());
                        cave_map.connect(tgt.unwrap(), new_node_idx);
                    }
                }
            }
        }
        // Get the distance matrix
        let cave_routes = cave_map.floyd_warshall();

        // Traverse the graph
        let mut curr_node = find_node_by_name(&cave_map, &"AA".to_string()).expect("Must start at node AA");
        let mut total_flow = 0;

        for time in (1..=30).rev() {
            println!("== Minute {} ==", 31-time);
            println!("{} valves are open", count_open_valves(&cave_map));

            let current_flow = calculate_current_flow(&cave_map);
            println!("Current flow is {}", current_flow);
            total_flow += current_flow;

            let next_node = select_next_move(&cave_map, &cave_routes, curr_node, time);

            if curr_node == next_node {
                cave_map.nodes[curr_node].data.is_open = true;
                println!("You open valve {}", cave_map.nodes[curr_node].data.name);
            } else {
                let available_flow;
                if cave_map.nodes[next_node].data.is_open {
                    available_flow = 0;
                } else {
                    available_flow = cave_map.nodes[next_node].data.flow_rate;
                }
                println!("You move to valve {} with optional flow of {}", cave_map.nodes[next_node].data.name, available_flow);
                curr_node = next_node;
            }
            println!("");

        }

        println!("Total flow was {}", total_flow);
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

struct Valve {
    name: String,
    flow_rate: u32,
    is_open: bool,
}

impl fmt::Display for Valve {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: flow={} Open={}", self.name, self.flow_rate, self.is_open)
    }
}

fn find_node_by_name(g: &Graph<Valve>, name: &String) -> Option<usize> {
    for n in &g.nodes {
        if &n.data.name == name {
            return Some(n.index);
        }
    }
    None
}

fn count_open_valves(g: &Graph<Valve>) -> usize {
    let mut open = 0;

    for n in &g.nodes {
        if n.data.is_open {
            open += 1;
        }
    }

    return open;
}

fn calculate_current_flow(g: &Graph<Valve>) -> u32 {
    let mut total = 0;

    for n in &g.nodes {
        if n.data.is_open {
            total += n.data.flow_rate;
        }
    }

    return total;
}

fn select_next_move(g: &Graph<Valve>, dist: &FloydWarshallResult, idx: usize, time_to_go: usize) -> usize {
    let mut new_idx = idx;
    let mut max_val = 0;

    if ! g.nodes[idx].data.is_open {
        max_val = g.nodes[idx].data.flow_rate * time_to_go as u32;
    }

    // if we can open the current valve, then we should
    if ! g.nodes[idx].data.is_open && g.nodes[idx].data.flow_rate > 0 {
        return new_idx;
    }

    let mut values: Vec<u32> = Vec::new();

    for _ in &g.nodes {
        values.push(0);
    }

    for n in &g.nodes {
        let n_idx = n.index;
        if ! n.data.is_open {
            // println!("Comparing {} to {}", n.data.flow_rate, dist[&(idx, n_idx)]);

            if n.data.flow_rate > dist.cost_matrix[&(idx, n_idx)] as u32 {
                // values[n_idx] = n.data.flow_rate - dist.cost_matrix[&(idx, n_idx)] as u32;
                values[n_idx] = (n.data.flow_rate - dist.cost_matrix[&(idx, n_idx)] as u32) * time_to_go as u32;
                // if values[n_idx] > max_val {
                //     new_idx = n_idx;
                //     max_val = values[n_idx];
                // }
            }
        }
    }

    println!("{:?}", values);

    // See if we can move to a neighboring valve
    /*
    for n in &g.nodes[idx].neighbors {
        if values[*n] > max_val {
            new_idx = *n;
            max_val = values[*n];
        }
    }
    */

    // if no neighbors, then just pick the largest value
    if new_idx == idx {
        for (i, v) in values.iter().enumerate() {
            if v > &max_val {
                new_idx = i;
                max_val = *v;
            }
        }
        // Get the next step towards that location
        new_idx = dist.next_matrix[&(idx, new_idx)];
    }

    return new_idx;
}

