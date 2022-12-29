use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::collections::HashSet;

struct GraphNode<T> {
    neighbors: HashSet<usize>,
    index: usize,
    data: T,
}

pub struct Graph<T> {
    nodes: Vec<GraphNode<T>>,
}

impl<T> GraphNode<T> {
    pub fn new(data: T) -> GraphNode<T> {
        let new_node = GraphNode{
            neighbors: HashSet::new(),
            index: 0,
            data: data
        };
        return new_node;
    }
}

impl<T: std::fmt::Display> Graph<T> {
    pub fn new() -> Graph<T> {
        let new_graph = Graph{
            nodes: Vec::new(),
        };
        return new_graph;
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
