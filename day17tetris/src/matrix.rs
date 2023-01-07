
pub struct Matrix<T> {
    values: Vec<T>,
    pub x_size: usize,
    pub y_size: usize,
}

impl<T: std::marker::Copy + std::cmp::PartialEq> Matrix<T> {
    pub fn new() -> Matrix<T> {
        return Matrix {
            values: Vec::new(),
            x_size: 0,
            y_size: 0,
        };
    }

    pub fn add_row(&mut self, row: Vec<T>) {
        self.values.extend_from_slice(&row);
        self.y_size += 1;
        if self.x_size == 0 {
            self.x_size = row.len();
        }
    }

    pub fn get(&self, x: usize, y: usize) -> T {
        return self.values[self.get_idx(x, y)];
    }

    pub fn set(&mut self, x: usize, y: usize, val: T) {
        let idx = self.get_idx(x, y);
        self.values[idx] = val;
    }

    pub fn get_idx(&self, x: usize, y: usize) -> usize {
        return y * self.x_size + x;
    }

    pub fn find_idx(&self, to_find: &T) -> Option<usize> {
        for (i, v) in self.values.iter().enumerate() {
            if v == to_find {
                return Some(i);
            }
        }
        return None;
    }

    pub fn find_all(&self, to_find: &T) -> Vec<usize> {
        let mut to_return: Vec<usize> = Vec::new();
        for (i, v) in self.values.iter().enumerate() {
            if v == to_find {
                to_return.push(i);
            }
        }
        return to_return;
    }

    pub fn row(&self, y: usize) -> Vec<T> {
        let start = y * self.x_size;
        return self.values[start..(start+self.x_size)].to_vec();
    }
}

