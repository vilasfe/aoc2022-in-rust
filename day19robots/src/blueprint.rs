use std::collections::HashMap;

pub struct Cost {
    pub resources: HashMap<String, u32>,
}

pub struct Blueprint {
    pub robot_cost: HashMap<String, Cost>,
}

impl Cost {
    pub fn new() -> Cost {
        return Cost{ resources: HashMap::new() };
    }
}

impl Blueprint {
    pub fn new() -> Blueprint {
        return Blueprint{ robot_cost: HashMap::new() };
    }
}

