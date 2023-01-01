use std::collections::VecDeque;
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

        // Problem 1 init
        // let time_bound = 30;
        // let helpers = 0;

        // Problem 2 init
        let time_bound = 26;
        let helpers = 1;

        // Traverse the graph
        let curr_node = find_node_by_name(&cave_map, &"AA".to_string()).expect("Must start at node AA");

        let starting_state = State{
            current_idx: curr_node,
            opened_valves: Vec::new(),
            time_elapsed: 0,
            total_flow: 0,
            helpers: helpers,
        };

        // Print results
        let final_val = solve(starting_state, time_bound, &cave_map, &cave_routes);
        println!("Total flow was {}", final_val);
    }
}

fn solve(starting_state: State, time_bound: u32, cave_map: &Graph<Valve>, cave_routes: &FloydWarshallResult) -> u32 {
    let mut flowing_valves = 0;
    for v in &cave_map.nodes {
        if v.data.flow_rate > 0 {
            flowing_valves += 1;
        }
    }

    let mut total_max_flow = 0;

    let mut queue: VecDeque<State> = VecDeque::new();

    queue.push_back(starting_state);

    while let Some(eval_state) = queue.pop_front() {

        // println!("Evaluating state from valve {} at time {} with flow so far {}", cave_map.nodes[eval_state.current_idx].data.name, eval_state.time_elapsed, eval_state.total_flow);
        let open_names: Vec<&String> = eval_state.opened_valves.iter().map(|i| &cave_map.nodes[*i].data.name).collect();
        // println!("Opened valves {:?}", open_names);

        let mut updated_flow = 0;
        if eval_state.helpers > 0 {
            let mut helper_state = eval_state.clone();
            helper_state.current_idx = find_node_by_name(&cave_map, &"AA".to_string()).expect("Must start at node AA");
            helper_state.opened_valves.clear();
            helper_state.time_elapsed = 0;
            helper_state.total_flow = 0;
            helper_state.helpers -= 1;

            let mut helper_cave = (*cave_map).clone();
            for v in helper_cave.nodes.iter_mut() {
                if eval_state.opened_valves.contains(&v.index) {
                    v.data.flow_rate = 0;
                }
            }

            let helper_flow = solve(helper_state, time_bound, &helper_cave, cave_routes);
            // println!("Helper flow was {}", helper_flow);
            updated_flow += helper_flow;
        }

        let time_to_go: u32;
        if eval_state.time_elapsed >= time_bound {
            time_to_go = 0;
        } else {
            time_to_go = time_bound - eval_state.time_elapsed;
        }

        // Figure out the best flow if we don't move and our helpers do all the work
        let end_val = stay_until_end(time_to_go, eval_state.total_flow, &eval_state.opened_valves, &cave_map);
        // println!("Ending flow from time {} projected to be {}+{}={}", eval_state.time_elapsed, updated_flow, end_val, updated_flow + end_val);
        total_max_flow = total_max_flow.max(updated_flow + end_val);

        // if all valves are open or we ran out the clock
        if eval_state.opened_valves.len() == flowing_valves || eval_state.time_elapsed >= time_bound {
            // the cut part of the branch-and-cut if we have no reason
            // to move
            continue;
        }

        // Add in a potential state for all remaining unopened valves
        // because we really just have to enumerate the TSP here
        for v in &cave_map.nodes {
            if v.data.flow_rate > 0 && ! eval_state.opened_valves.contains(&v.index) {
                // Get the distance plus the opening time
                let cost = &cave_routes.cost_matrix[&(eval_state.current_idx, v.index)] + 1;
                let new_elapsed = eval_state.time_elapsed + cost as u32;

                // If we bust the time limit, then just run out the clock
                if new_elapsed >= time_bound {
                    continue;
                }

                // We're still here so make a new state and push it into
                // the BFS queue for future evaluation
                let new_flow: u32 = eval_state.opened_valves.iter().map(|i| &cave_map.nodes[*i].data.flow_rate).sum();
                let new_total_flow = eval_state.total_flow + (new_flow * cost as u32);
                let mut new_opened = eval_state.opened_valves.clone();
                new_opened.push(v.index);

                queue.push_back(State {
                    current_idx: v.index,
                    opened_valves: new_opened,
                    time_elapsed: new_elapsed,
                    total_flow: new_total_flow,
                    helpers: eval_state.helpers,
                });
            }
        }
    }
    return total_max_flow;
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

#[derive(Clone)]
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

// #[derive(Debug, Hash, PartialEq, Eq, Clone)]
#[derive(Clone)]
struct State {
    opened_valves: Vec<usize>,
    current_idx: usize,
    time_elapsed: u32,
    total_flow: u32,
    helpers: u32,
}

fn stay_until_end(time_to_go: u32, total_so_far: u32, opened_valves: &Vec<usize>, game_world: &Graph<Valve>) -> u32 {
    // calculate new flow scenario
    let new_flow: u32 = opened_valves.iter().map(|i| &game_world.nodes[*i].data.flow_rate).sum();
    return total_so_far + time_to_go * new_flow;
}

