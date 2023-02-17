use std::cmp;
use std::collections::HashMap;
use std::collections::HashSet;
use std::env;
use std::fmt;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::process;

pub mod graph;

use crate::graph::Graph;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing args: {err}");
        process::exit(1);
    });

    println!("Reading file {}", config.file_path);

    let mut droplet: Graph<Cube> = Graph::new();
    let mut max_heap_x: HashMap<(u32,u32),u32> = HashMap::new();
    let mut min_heap_x: HashMap<(u32,u32),u32> = HashMap::new();
    let mut max_heap_y: HashMap<(u32,u32),u32> = HashMap::new();
    let mut min_heap_y: HashMap<(u32,u32),u32> = HashMap::new();
    let mut max_heap_z: HashMap<(u32,u32),u32> = HashMap::new();
    let mut min_heap_z: HashMap<(u32,u32),u32> = HashMap::new();

    let mut min_x = u32::MAX;
    let mut max_x = 0;
    let mut min_y = u32::MAX;
    let mut max_y = 0;
    let mut min_z = u32::MAX;
    let mut max_z = 0;

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                let split_l: Vec<String> = l.split(',').map(|s| s.to_string()).collect();
                let x = split_l[0].parse::<u32>().unwrap();
                let y = split_l[1].parse::<u32>().unwrap();
                let z = split_l[2].parse::<u32>().unwrap();

                let new_cube_idx = droplet.add_node( Cube{ x:x, y:y, z:z } );

                let mut touching_list = Vec::new();

                for n in &droplet.nodes {
                    if droplet.nodes[new_cube_idx].data.touching(&n.data) {
                        touching_list.push(n.index);
                    }
                }

                for n_idx in &touching_list {
                    droplet.connect(*n_idx, new_cube_idx);
                    droplet.connect(new_cube_idx, *n_idx);
                }

                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                min_z = min_z.min(z);
                max_z = max_z.max(z);

                // Account for pockets
                max_heap_x.entry((y,z)).and_modify(|m| *m = cmp::max(*m,x)).or_insert(x);
                min_heap_x.entry((y,z)).and_modify(|m| *m = cmp::min(*m,x)).or_insert(x);
                max_heap_y.entry((x,z)).and_modify(|m| *m = cmp::max(*m,y)).or_insert(y);
                min_heap_y.entry((x,z)).and_modify(|m| *m = cmp::min(*m,y)).or_insert(y);
                max_heap_z.entry((x,y)).and_modify(|m| *m = cmp::max(*m,z)).or_insert(z);
                min_heap_z.entry((x,y)).and_modify(|m| *m = cmp::min(*m,z)).or_insert(z);

            }
        }
        // Print results
        let vertices = droplet.nodes.len();
        let mut edges_2 = 0;
        for n in &droplet.nodes {
            edges_2 += n.neighbors.len();
        }
        let total_area = vertices * 6 - edges_2;
        println!("Your droplet has {} cubes connected {} times for a total of {} surface area", vertices, edges_2, total_area);

        let no_interior = max_heap_x.len() + min_heap_x.len() + max_heap_y.len() + min_heap_y.len() + max_heap_z.len() + min_heap_z.len();
        println!("Not including interior air pockets, that is a surface area of {}", no_interior);

        // Now we need to find the bubbles so start with the bounding box
        println!("Bounding box is x = {},{}, y = {},{}, z = {},{}", min_x, max_x, min_y, max_y, min_z, max_z);

        // create a list of visited nodes starting with the droplet
        let mut seen = HashSet::new();
        for c in &droplet.nodes {
            seen.insert(c.data);
        }

        let mut bubbles: Vec<Graph<Cube>> = Vec::new();
        let mut outside: Graph<Cube> = Graph::new();

        // now actually iterate
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                'cubeloop: for z in min_z..=max_z {
                    let tmp_cube = Cube{ x:x, y:y, z:z };
                    if seen.contains(&tmp_cube) {
                        continue 'cubeloop;
                    }

                    // mark the node as visited
                    seen.insert(tmp_cube);

                    let mut found = false;
                    // see if this node belongs outside
                    // println!("Testing {}", tmp_cube);
                    if tmp_cube.x == min_x || tmp_cube.x == max_x ||
                       tmp_cube.y == min_y || tmp_cube.y == max_y ||
                       tmp_cube.z == min_z || tmp_cube.z == max_z {
                           found = true;
                    }

                    // Check if this is touching a node in the outside
                    if ! found {
                        for n in &outside.nodes {
                            if tmp_cube.touching(&n.data) {
                                found = true;
                                break;
                            }
                        }
                    }

                    if found {
                        // println!("Cube is outside");
                        outside.add_node(tmp_cube);
                        continue 'cubeloop;
                    }

                    // see if this node touches a bubble
                    let mut found_idx = 0;
                    'foundbubble: for (b_idx, b) in bubbles.iter().enumerate() {
                        for n in &b.nodes {
                            if tmp_cube.touching(&n.data) {
                                found = true;
                                found_idx = b_idx;
                                break 'foundbubble;
                            }
                        }
                    }

                    if found {
                        let new_cube_idx = bubbles[found_idx].add_node(tmp_cube);

                        let mut touching_list = Vec::new();

                        for n in &bubbles[found_idx].nodes {
                            if bubbles[found_idx].nodes[new_cube_idx].data.touching(&n.data) {
                                touching_list.push(n.index);
                            }
                        }

                        for n_idx in &touching_list {
                            bubbles[found_idx].connect(*n_idx, new_cube_idx);
                            bubbles[found_idx].connect(new_cube_idx, *n_idx);
                        }
                        continue 'cubeloop;
                    }


                    if ! found {
                        // this is a new bubble
                        println!("Starting new bubble from cube {}", tmp_cube);
                        let mut new_bubble: Graph<Cube> = Graph::new();
                        new_bubble.add_node(tmp_cube);
                        bubbles.push(new_bubble);
                    }
                }
            }
        }

        // see if we should combine more bubbles
        println!("Checking for additional adjacent bubbles");
        'adjacentbubbles: loop {
            let mut combined = false;
            for b1 in 0..bubbles.len()-1 {
                if bubbles[b1].nodes.len() > 0 {
                    let mut to_combine = Vec::new();
                    for b2 in b1+1..bubbles.len() {
                        if bubbles[b2].nodes.len() > 0 {
                            if are_graphs_adjacent(&bubbles[b1], &bubbles[b2]) {
                                to_combine.push(b2);
                            }
                        }
                    }
                    for g in to_combine {
                        combined = true;
                        combine_graphs(&mut bubbles, b1, g);
                    }
                }
            }
            if ! combined {
                break 'adjacentbubbles;
            }
        }

        // Check for bad graphs
        for b in &bubbles {
            if b.nodes.len() > 1 && b.has_duplicate_nodes() {
                println!("Found Graph with duplicate nodes");
            }
        }

        // Remove any bubbles that are touching the outside, so not really bubbles
        println!("Checking for outside bubbles");
        for b_idx in 0..bubbles.len() {
            if are_graphs_adjacent(&outside, &bubbles[b_idx]) {
                println!("Bubble {} was really outside", b_idx);
                outside.nodes.append(&mut bubbles[b_idx].nodes);
                bubbles[b_idx].nodes.clear();
            }
        }

        println!("Trying a second time to find outside bubbles");

        // Twice for good measure
        for b_idx in 0..bubbles.len() {
            if are_graphs_adjacent(&outside, &bubbles[b_idx]) {
                println!("Bubble {} was really outside", b_idx);
                outside.nodes.append(&mut bubbles[b_idx].nodes);
                bubbles[b_idx].nodes.clear();
            }
        }

        // now that we have the bubbles, count their surface area
        println!("Counting surface area");
        let mut bubble_area = 0;
        for (b_idx, b) in bubbles.iter().enumerate() {
            let vertices = b.nodes.len();
            let mut edges_2 = 0;
            for n in &b.nodes {
                edges_2 += n.neighbors.len();
            }
            bubble_area += vertices * 6 - edges_2;
            println!("Added {} area from bubble {}", vertices * 6 - edges_2, b_idx);
        }

        println!("Found {} bubbles with a total area of {}", bubbles.len(), bubble_area);
        println!("Total external area of the droplet is {}", total_area - bubble_area);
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

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct Cube {
    x: u32,
    y: u32,
    z: u32,
}

impl Cube {
    fn touching(&self, other: &Cube) -> bool {

        // return false if it's the same cube
        if self.x == other.x && self.y == other.y && self.z == other.z {
            return false;
        }

        // now return true if there is exactly one shared face
        if self.x == other.x && self.y == other.y && self.z.abs_diff(other.z) <= 1 {
            return true;
        }
        if self.x == other.x && self.y.abs_diff(other.y) <= 1 && self.z == other.z {
            return true;
        }
        if self.x.abs_diff(other.x) <= 1 && self.y == other.y && self.z == other.z {
            return true;
        }

        // Otherwise return false
        return false;
    }
}

impl fmt::Display for Cube {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "x={} y={} z={}", self.x, self.y, self.z)
    }

}

fn are_graphs_adjacent(left: &Graph<Cube>, right: &Graph<Cube>) -> bool {
    for n1 in &left.nodes {
        for n2 in &right.nodes {
            if n1.data.touching(&n2.data) {
                return true;
            }
        }
    }
    false
}

fn combine_graphs(bubbles: &mut Vec<Graph<Cube>>, left: usize, right: usize) {
    println!("Combining graphs {}({}) and {}({})",
             left, bubbles[left].nodes.len(),
             right, bubbles[right].nodes.len());
    // Copy the nodes to a temp variable to allow borrowing
    let rt: Graph<Cube> = bubbles[right].clone();
    for n in rt.nodes {
        // Add the node
        let new_idx = bubbles[left].add_node(n.data);

        // Check the neighbors
        let mut touching_list = Vec::new();
        {
            for n in &bubbles[left].nodes {
                if bubbles[left].nodes[new_idx].data.touching(&n.data) {
                    touching_list.push(n.index);
                }
            }
        }

        for n_idx in &touching_list {
            bubbles[left].connect(*n_idx, new_idx);
            bubbles[left].connect(new_idx, *n_idx);
        }
    }
    println!("New size of {} is {}", left, bubbles[left].nodes.len());
    bubbles[right].nodes.clear();
}
