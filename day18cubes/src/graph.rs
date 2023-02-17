use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::HashSet;

pub struct GraphNode<T> {
    pub neighbors: HashSet<usize>,
    pub index: usize,
    pub data: T,
}

pub struct Graph<T> {
    pub nodes: Vec<GraphNode<T>>,
}

impl<T: Clone> GraphNode<T> {
    pub fn new(data: T) -> GraphNode<T> {
        let new_node = GraphNode{
            neighbors: HashSet::new(),
            index: 0,
            data: data
        };
        return new_node;
    }

    fn clone(&self) -> GraphNode<T> {
        return GraphNode {
            neighbors: self.neighbors.clone(),
            index: self.index.clone(),
            data: self.data.clone(),
        };
    }
}

pub struct FloydWarshallResult {
    pub cost_matrix: HashMap<(usize, usize), usize>,
    pub next_matrix: HashMap<(usize, usize), usize>,
}

impl<T: std::fmt::Display + Clone + std::cmp::PartialEq> Graph<T> {
    pub fn new() -> Graph<T> {
        let new_graph = Graph{
            nodes: Vec::new(),
        };
        return new_graph;
    }

    pub fn clone(&self) -> Graph<T> {
        let mut nodes = Vec::new();
        for n in &self.nodes {
            nodes.push(n.clone());
        }
        return Graph::<T> {
            nodes: nodes,
        };
    }

    pub fn add_node(&mut self, contents: T) -> usize {
        let idx = self.nodes.len();
        self.nodes.push(GraphNode::new(contents));
        self.nodes[idx].index = idx;
        return idx;
    }

    pub fn connect(&mut self, node1: usize, node2: usize) {
        // println!("Connecting {}: {} and {}: {}", node1, self.nodes[node1].data, node2, self.nodes[node2].data);
        let add1 = self.nodes[node2].index;
        self.nodes[node1].neighbors.insert(add1);
    }

    pub fn dijkstra(&self, start: usize) -> HashMap<usize, usize> {
        let mut dist_map: HashMap<usize, usize> = HashMap::new();

        dist_map.insert(start, 0);

        let mut heap = BinaryHeap::new();
        heap.push(State{ cost: 0, position: start });

        while let Some(State{ cost, position }) = heap.pop() {
            // println!("Processing node {}", position);
            // If we already have a better way, then ignore this step
            if dist_map.contains_key(&position) && cost > dist_map[&position] {
                continue;
            }

            // For each node we can reach, see if current node offers a
            // better path (relax step)
            for n in &self.nodes[position].neighbors {
                let next = State{ cost: cost + 1, position: *n };
                // println!("  Should we add {} at cost {}?", n, cost + 1);
                if dist_map.contains_key(n) {
                    // println!("    Current {} is {}", n, dist_map[&n]);
                }
                if ! dist_map.contains_key(n) || next.cost < dist_map[&n] {
                    // println!("    Adding {} to heap", n);
                    heap.push(next);
                    dist_map.entry(next.position).and_modify(|p| *p = next.cost).or_insert(next.cost);
                }
            }
        }

        return dist_map;
    }

    pub fn floyd_warshall(&self) -> FloydWarshallResult {
        let mut dist_map: HashMap<(usize, usize), usize> = HashMap::new();
        let mut next_map: HashMap<(usize, usize), usize> = HashMap::new();

        // Init distances to something far and reflection to 0
        for n in &self.nodes {
            for n2 in &self.nodes {
                dist_map.insert((n.index, n2.index), self.nodes.len() * self.nodes.len());
            }
            if let Some(own_node) = dist_map.get_mut(&(n.index, n.index)) {
                *own_node = 0;
                next_map.insert((n.index, n.index), n.index);
            }
            for n3 in &n.neighbors {
                if let Some(neighbor) = dist_map.get_mut(&(n.index, self.nodes[*n3].index)) {
                    *neighbor = 1;
                    next_map.insert((n.index, self.nodes[*n3].index), *n3);
                }
            }
        }

        for k in &self.nodes {
            for i in &self.nodes {
                for j in &self.nodes {
                    let ik;
                    let kj;
                    {
                        ik = *dist_map.get(&(i.index, k.index)).unwrap();
                        kj = *dist_map.get(&(k.index, j.index)).unwrap();
                    }
                    let ij = dist_map.get_mut(&(i.index, j.index)).unwrap();
                    if *ij > ik + kj {
                        *ij = ik + kj;
                        let neighbor;
                        {
                            neighbor = *next_map.get(&(i.index, k.index)).expect("Not connected");
                        }
                        next_map.insert((i.index, j.index), neighbor);
                    }
                }
            }
        }

        return FloydWarshallResult{ cost_matrix: dist_map, next_matrix: next_map };
    }

    pub fn has_duplicate_nodes(&self) -> bool {
        for n1 in 0..self.nodes.len()-1 {
            for n2 in n1+1..self.nodes.len() {
                if &self.nodes[n1].data == &self.nodes[n2].data {
                    return true;
                }
            }
        }
        false
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct State {
    cost: usize,
    position: usize,
}

// Implement a new ordering for a min-heap vs a max-heap
impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost)
            .then_with(|| self.position.cmp(&other.position))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
