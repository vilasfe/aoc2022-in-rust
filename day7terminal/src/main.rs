use std::collections::HashSet;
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

    let mut fs_root = FsTree::new(FsStat{ is_directory: true, own_size: 0 });
    let mut reading_terminal: bool = false;

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                if l.starts_with("$ ") {
                    // parse the terminal command
                    reading_terminal = false;
                    if l.starts_with("$ cd") {
                        let new_dir = l[5..l.len()].to_string();
                        if new_dir == "/" {
                            fs_root.use_root_dir();
                        }
                        else {
                            fs_root.change_directory(&new_dir);
                        }
                    }
                    else if l.starts_with("$ ls") {
                        reading_terminal = true;
                    }
                }
                else
                {
                    // parse the terminal output
                    if ! reading_terminal {
                        // How did we get here?
                        println!("Should have had a command first");
                        process::exit(1);
                    }
                    else {
                        let split_l: Vec<String> = l.split(' ').map(|s| s.to_string()).collect();

                        if ! fs_root.has_child(&split_l[1].to_string()) {
                            // Create the child and add it
                            let dir:bool;
                            let size: usize;

                            if split_l[0] == "dir" {
                                dir = true;
                                size = 0;
                            }
                            else {
                                dir = false;
                                size = split_l[0].parse::<usize>().unwrap();
                            }

                            let new_child = FsStat{ is_directory: dir, own_size: size };

                            fs_root.add_child(split_l[1].to_string(), new_child);
                        }
                    }
                }
            }
        }

        let mut threshold_size: usize = 0;
        for i in &fs_root.fsnodes {
            if i.data.is_directory {
                let tmp_size = total_size(&fs_root, i.index);
                if tmp_size <= 100000 {
                    threshold_size += tmp_size;
                }
            }
        }

        let mut should_delete = fs_root.root;
        let needed_size = total_size(&fs_root, fs_root.root) + 30000000 - 70000000;
        let mut should_delete_size = 70000000;
        for i in &fs_root.fsnodes {
            if i.data.is_directory {
                let tmp_size = total_size(&fs_root, i.index);
                if tmp_size <= should_delete_size && tmp_size >= needed_size  {
                    should_delete = i.index;
                    should_delete_size = tmp_size;
                }
            }
        }

        // Print results
        print_preorder(&fs_root, fs_root.root, "".to_string());
        println!("Total less than threshold of 100000: {}", threshold_size);
        println!("Recommend deleting '{}' with size {}", fs_root.fsnodes[should_delete].name, should_delete_size);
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

struct FsStat {
    is_directory: bool,
    own_size: usize,
}

struct FsNode<T> {
    children: HashSet<usize>,
    parent: Option<usize>,
    index: usize,
    name: String,
    data: T,
}

struct FsTree<T> {
    fsnodes: Vec<FsNode<T>>,
    root: usize,
    current: Option<usize>,
}

impl<T> FsNode<T> {
    fn new(name: String, data: T) -> FsNode<T> {
        let new_node = FsNode{
            children: HashSet::new(),
            parent: None,
            index: 0,
            name: name,
            data: data
        };
        return new_node;
    }
}

impl<T> FsTree<T> {
    fn new(first_node: T) -> FsTree<T> {
        let mut new_tree = FsTree {
            fsnodes: Vec::new(),
            root: 0,
            current: None
        };
        new_tree.fsnodes.push(FsNode::new("".to_string(), first_node));
        return new_tree;
    }

    fn use_root_dir(&mut self) {
        self.current = Some(self.root);
    }

    fn change_directory(&mut self, new_dir: &String) {
        println!("Switching to '{}'", new_dir);
        let current_dir = self.current.expect("No current directory");
        if new_dir == ".." {
            let parent_dir_idx = self.fsnodes[current_dir].parent.expect("No parent directory for current");
            self.current = Some(parent_dir_idx);
        }
        else {
            if ! self.has_child(&new_dir) {
                println!("No such file or directory");
                process::exit(1);
            }
            self.current = Some(self.child(&new_dir).as_ref().unwrap().index);
        }
    }

    fn has_child(&self, child_name: &String) -> bool {
        let curr_dir = self.current.expect("No current directory");
        for i in &self.fsnodes[curr_dir].children {
            if self.fsnodes[*i].name.as_str() == child_name.as_str() {
                return true;
            }
        }
        return false;
    }

    fn child(&mut self, child_name: &String) -> Option<&FsNode<T>> {
        let curr_dir = self.current.expect("No current directory");
        for i in &self.fsnodes[curr_dir].children {
            if self.fsnodes[*i].name.as_str() == child_name.as_str() {
                return Some(&self.fsnodes[*i]);
            }
        }
        return None;
    }

    fn add_child(&mut self, name: String, child: T) {
        let idx = self.fsnodes.len();
        let curr_idx = self.current.expect("No current directory");

        self.fsnodes.push(FsNode::new(name, child));
        self.fsnodes[idx].index = idx;
        self.fsnodes[idx].parent = Some(curr_idx);
        self.fsnodes[curr_idx].children.insert(idx);
    }
}

fn print_preorder(tree: &FsTree<FsStat>, start_idx: usize, indent: String) {
    if tree.fsnodes[start_idx].data.is_directory {
        println!("{} - {} (dir, contents size={})", indent, tree.fsnodes[start_idx].name, total_size(tree, start_idx));
        for d in &tree.fsnodes[start_idx].children {
            print_preorder(tree, *d, indent.as_str().to_owned()+"  ");
        }
    }
    else {
        println!("{} - {} (file, size={})", indent, tree.fsnodes[start_idx].name, tree.fsnodes[start_idx].data.own_size);
    }
}

fn total_size(tree: &FsTree<FsStat>, start_idx: usize) -> usize {
    let mut total: usize = 0;

    if tree.fsnodes[start_idx].data.is_directory {
        for d in &tree.fsnodes[start_idx].children {
            total += total_size(tree, *d);
        }
    }
    else {
        total += tree.fsnodes[start_idx].data.own_size;
    }

    return total;
}

