use std::{cmp::min, collections::HashSet};

use crate::{shared, tasks::Task};

pub struct Day03 {
    input: Vec<String>,
}
impl Task for Day03 {
    fn new(input: &str) -> Self {
        Self {
            input: shared::read_file(input),
        }
    }

    fn task_a(&self) -> i64 {
        let map = self.build_map();
        let mut sorted: Vec<(usize, usize)> = map.iter().cloned().collect();

        sorted.sort_unstable();
        sorted.reverse();
        let mut counter: i64 = 0;
        for entry in sorted {
            for i in 1..=min(entry.0, entry.1) {
                if is_square(&map, entry, i) {
                    counter += 1;
                }
            }
        }
        counter
    }

    fn task_b(&self) -> i64 {
        todo!()
    }
}

impl Day03 {
    fn build_map(&self) -> HashSet<(usize, usize)> {
        let mut map = HashSet::new();
        for (i, row) in self.input.iter().enumerate() {
            for (j, c) in row.chars().enumerate() {
                if c == '#' {
                    map.insert((i, j));
                }
            }
        }
        map
    }
}

fn is_square(map: &HashSet<(usize, usize)>, entry: (usize, usize), i: usize) -> bool {
    map.contains(&(entry.0 - i, entry.1 - i))
        && map.contains(&(entry.0 - i, entry.1))
        && map.contains(&(entry.0, entry.1 - i))
}

#[cfg(test)]
mod tests {
    use super::Day03;
    use crate::tasks::Task;
    type T = Day03;
    const DAY: &str = "03";

    #[test]
    fn test_a() {
        let task = T::new(&format!("test{DAY}"));
        let result = task.task_a();
        assert_eq!(result, 1);
    }

    #[test]
    fn task_a() {
        let task = T::new(&format!("{DAY}"));
        let result = task.task_a();
        assert_eq!(result, 361);
    }

    #[test]
    fn test_b() {
        let task = T::new(&format!("test{DAY}"));
        let result = task.task_b();
        assert_eq!(result, -1);
    }

    #[test]
    fn task_b() {
        let task = T::new(&format!("{DAY}"));
        let result = task.task_b();
        assert_eq!(result, -1);
    }
}
