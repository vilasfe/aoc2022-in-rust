use std::cmp;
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

    let mut sensors: Vec<Sensor> = Vec::new();
    let mut beacons: Vec<Beacon> = Vec::new();

    if let Ok(lines) = read_lines(config.file_path) {
        for line in lines {
            if let Ok(l) = line {
                // Process line
                let split_l: Vec<String> = l.split(' ').map(|s| s.to_string()).collect();
                let sensor_x = split_l[2].split([',', '=', 'x']).map(|s| s.to_string()).collect::<String>().parse::<i32>().unwrap();
                let sensor_y = split_l[3].split([',', '=', 'y', ':']).map(|s| s.to_string()).collect::<String>().parse::<i32>().unwrap();
                let beacon_x = split_l[8].split([',', '=', 'x']).map(|s| s.to_string()).collect::<String>().parse::<i32>().unwrap();
                let beacon_y = split_l[9].split([',', '=', 'y', ':']).map(|s| s.to_string()).collect::<String>().parse::<i32>().unwrap();

                let sensor_rad = (sensor_x - beacon_x).abs() + (sensor_y - beacon_y).abs();

                sensors.push(Sensor{ x: sensor_x, y: sensor_y, range: sensor_rad as usize });
                beacons.push(Beacon{ x: beacon_x, y: beacon_y });
            }
        }

        // Find min/max x
        let mut min_x = sensors[0].x;
        let mut max_x = sensors[0].x;

        for s in &sensors {
            min_x = cmp::min(min_x, s.x);
            max_x = cmp::max(max_x, s.x);
        }
        for b in &beacons {
            min_x = cmp::min(min_x, b.x);
            max_x = cmp::max(max_x, b.x);
        }

        // Print results
        let mut closed = count_closed(&sensors, &beacons, 10, min_x, max_x);
        println!("Closed spots on row 10: {}", closed.closed);

        closed = count_closed(&sensors, &beacons, 2000000, min_x, max_x);
        println!("Closed spots on row 2000000: {}", closed.closed);

        // Find the only row that has exactly 1 open spot in bounds
        for row in 0..21 {
            let current_closed = count_closed(&sensors, &beacons, row, 0, 21);
            // println!("Current closed for row {}: {}", row, current_closed);
            if ! current_closed.open_locations.is_empty() {
                println!("Found beacon row at: {}", row);
                for l in current_closed.open_locations {
                    let tuning_freq = (l+1) * 4000000 + row;
                    println!("Tuning Freq for {},{} is {}", l, row, tuning_freq);
                }
            }
        }

        let open_points = find_open_points(&sensors, 0, 20, 0, 20);
        println!("Open points: {:?}", open_points);
        for p in open_points {
            let tuning_freq = (p.0) * 4000000 + p.1;
            println!("Tuning Freq for {},{} is {}", p.0, p.1, tuning_freq);
        }

        // Do it again for the larger input set
        /*
        if sensors.len() > 21 {
            for row in 0..4000001 {
                let mut current_closed = count_closed(&sensors, &beacons, row, 0, 4000001);
                // println!("Current closed for row {}: {}", row, current_closed);
                if ! current_closed.open_locations.is_empty() {
                    println!("Found beacon row at: {}", row);
                    for l in current_closed.open_locations {
                        let tuning_freq = (l+1) * 4000000 + row;
                        println!("Tuning Freq for {},{} is {}", l, row, tuning_freq);
                    }
                }
            }
        } */

        if sensors.len() > 21 {
            let open_points = find_open_points(&sensors, 0, 4000000, 0, 4000000);
            println!("Open points: {:?}", open_points);
            for p in open_points {
                let tuning_freq: i64 = (p.0 as i64) * 4000000 + p.1 as i64;
                println!("Tuning Freq for {},{} is {}", p.0, p.1, tuning_freq);
            }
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

struct Sensor {
    x: i32,
    y: i32,
    range: usize,
}

struct Beacon {
    x: i32,
    y: i32,
}

struct OpenLocationsThisRow {
    closed: usize,
    closed_in_bounds: usize,
    open_locations: Vec<i32>,
}

fn count_closed(sensors: &Vec<Sensor>, beacons: &Vec<Beacon>, row: i32, min_x: i32, max_x: i32) -> OpenLocationsThisRow {

    let mut result = OpenLocationsThisRow {
        closed: 0,
        closed_in_bounds: 0,
        open_locations: Vec::new(),
    };

    let mut min_mut_x = min_x;
    let mut max_mut_x = max_x;

    let mut starts: Vec<i32> = Vec::new();
    let mut stops: Vec<i32> = Vec::new();

    for s in sensors {
        let dist: i32 = (row - s.y).abs().try_into().unwrap();
        let to_go: i32 = s.range as i32 - dist;
        if to_go > 0 {
            // println!("Sensor {},{} with range {} has {} to go at a distance of {}", s.x, s.y, s.range, to_go, dist);
            // println!("Adding start at: {}", s.x - to_go);
            // println!("Adding stop at: {}", s.x + to_go);
            min_mut_x = cmp::min(min_mut_x, s.x - to_go - 1);
            max_mut_x = cmp::max(max_mut_x, s.x + to_go + 1);
            starts.push(s.x - to_go);
            stops.push(s.x + to_go + 1);
        }
    }

    let mut beacons_this_row: Vec<i32> = Vec::new();
    for b in beacons {
        if b.y == row {
            beacons_this_row.push(b.x);
        }
    }
    beacons_this_row.sort();

    if starts.len() == 0 {
        return result;
    }

    starts.sort();
    stops.sort();

    let mut curr_start = 0;
    let mut curr_stop = 0;
    let mut curr_beacon = 0;
    let mut status = 0;

    // println!("curr_start = {} but min_x = {}", starts[curr_start], min_mut_x);
    // println!("Starting at {}", min_mut_x);
    // println!("last stop = {} but max_x = {}", stops[stops.len()-1], max_mut_x);
    // println!("Stopping at {}", max_mut_x);
    // println!("Checking row {}", row);
    for curr_x in min_mut_x..max_mut_x {
        while curr_start < starts.len() && curr_x == starts[curr_start] {
            // println!("Increasing count to {} at {}", status+1, curr_x);
            status += 1;
            curr_start += 1;
        }
        while curr_stop < stops.len() && curr_x == stops[curr_stop] {
            // println!("Decreasing count to {} at {} with {} more stops to go", status-1,  curr_x, stops.len() - curr_stop);
            status -= 1;
            curr_stop += 1;
        }
        if status != 0 {
            if curr_beacon < beacons_this_row.len() && beacons_this_row[curr_beacon] == curr_x {
                curr_beacon += 1;
            } else {
                result.closed += 1;
                if min_x <= curr_x && curr_x <= max_x {
                    result.closed_in_bounds += 1;
                }
            }
        }
        if status == 0 && min_x <= curr_x && curr_x < max_x {
            // println!("Pushing {}, {}", curr_x, row);
            result.open_locations.push(curr_x);
        }
    }

    return result;
}

fn find_open_points(sensors: &Vec<Sensor>, min_x: i32, max_x: i32, min_y: i32, max_y: i32) -> Vec<(i32, i32)> {
    let mut result: Vec<(i32, i32)> = Vec::new();

    for s in sensors {
        // Check top-left edge
        let mut y = s.y;
        for x in (s.x - s.range as i32)..=s.x {
            if min_x <= x && x <= max_x && min_y <= y && y <= max_y
                && seen_by((x,y), sensors) == 0 {
                    result.push((x,y));
            }
            y -= 1;
        }

        // check top-right edge
        for x in s.x..=(s.x + s.range as i32) {
            if min_x <= x && x <= max_x && min_y <= y && y <= max_y
                && seen_by((x,y), sensors) == 0 {
                    result.push((x,y));
            }
            y += 1;
        }

        // check bottom-left edge
        y = s.y;
        for x in (s.x - s.range as i32)..=s.x {
            if min_x <= x && x <= max_x && min_y <= y && y <= max_y
                && seen_by((x,y), sensors) == 0 {
                    result.push((x,y));
            }
            y += 1;
        }

        // check bottom-right edge
        for x in (s.x - s.range as i32)..=s.x {
            if min_x <= x && x <= max_x && min_y <= y && y <= max_y
                && seen_by((x,y), sensors) == 0 {
                    result.push((x,y));
            }
            y -= 1;
        }
    }
    return result;
}

fn seen_by(point: (i32, i32), sensors: &Vec<Sensor>) -> usize {
    let mut result = 0;

    for s in sensors {
        if (point.0 - s.x).abs() + (point.1 - s.y).abs() <= s.range as i32 {
            result += 1;
        }
    }

    return result;
}

