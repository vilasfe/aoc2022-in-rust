use std::cmp;
use std::collections::HashMap;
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

    let mut snake: Vec<(i32, i32)> = Vec::new();
    let mut visited: HashMap<usize, HashSet<(i32, i32)>> = HashMap::new();

    for i in 0..10 {
        snake.push((0, 0));
        visited.insert(i, HashSet::new());
        if let Some(x) = visited.get_mut(&i) {
            x.insert((0, 0));
        }
    }

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                let split_l: Vec<String> = l.split(' ').map(|s| s.to_string()).collect();

                let dir = &split_l[0];
                let dist = split_l[1].parse::<usize>().unwrap();
                println!("{} {}", dir, dist);
                for _ in 0..dist {
                    move_tail(&mut snake, &dir);
                    // println!("{:?}", snake);
                    // println!("Current intermediate snake");
                    // print_snake(snake.iter().copied().collect());
                    for i in 0..snake.len() {
                        if let Some(x) = visited.get_mut(&i) {
                            x.insert(snake[i]);
                        }
                    }
                }
                println!("Current snake");
                print_snake(snake.iter().copied().collect());
            }
        }
        // Print results
        println!("Position 2 has visited {} unique positions.", visited[&1].len());
        println!("Position 10 has visited {} unique positions.", visited[&9].len());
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

fn move_tail(head: &mut Vec<(i32, i32)>, dir: &String) {
    match dir.as_str() {
        "R" => head[0].0 += 1,
        "L" => head[0].0 -= 1,
        "U" => head[0].1 += 1,
        "D" => head[0].1 -= 1,
        _ => println!("Unknown input"),
    }

    // Check if we need to move the tail
    for i in 1..head.len() {
        let to_move = (head[i].0 - head[i-1].0, head[i].1 - head[i-1].1);
        if (to_move.0).abs() > 1 || (to_move.1).abs() > 1 {
            if to_move.0 >= 1 {
                head[i].0 -= 1;
            }
            if to_move.0 <= -1 {
                head[i].0 += 1;
            }
            if to_move.1 >= 1 {
                head[i].1 -= 1;
            }
            if to_move.1 <= -1 {
                head[i].1 += 1;
            }
        } else {
            break;
        }
    }
}

fn print_snake(head: Vec<(i32, i32)>) {
    let mut min_x = 0;
    let mut max_x = 1;
    let mut min_y = 0;
    let mut max_y = 1;

    for s in &head {
        min_x = cmp::min(min_x, s.0);
        max_x = cmp::max(max_x, s.0);
        min_y = cmp::min(min_y, s.1);
        max_y = cmp::max(max_y, s.1);
    }

    for y in (min_y..max_y+1).rev() {
        let mut line: String = "".to_string();
        for x in min_x..max_x+1 {
            // println!("Printing {}, {}", x, y);
            // println!("head[0] is {}, {}", head[0].0, head[0].1);
            let mut to_append: String = ".".to_string();
            if head[0].0 == x && head[0].1 == y {
                to_append = "H".to_string();
            } else {
                for i in 1..head.len() {
                    if head[i].0 == x && head[i].1 == y {
                        to_append = i.to_string();
                        break;
                    }
                }
            }
            line += &to_append;
        }
        println!("{}", line);
    }

}

