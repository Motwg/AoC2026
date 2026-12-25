use std::{cmp::min, collections::HashSet};

use crate::{shared, tasks::Task};

pub struct Day03 {
    map: HashSet<(usize, usize)>,
}

impl Task for Day03 {
    fn new(input: &str) -> Self {
        Self {
            map: build_map(shared::read_file(input)),
        }
    }

    fn task_a(&self) -> i64 {
        let mut sorted: Vec<(usize, usize)> = self.map.iter().cloned().collect();

        sorted.sort_unstable();
        sorted.reverse();
        let mut counter: i64 = 0;
        for entry in sorted {
            for i in 1..=min(entry.0, entry.1) {
                if is_square_strict(&self.map, entry, i) {
                    counter += 1;
                }
            }
        }
        counter
    }

    fn task_b(&self) -> i64 {
        let mut counter: i64 = 0;
        let mut map = self.map.clone();

        for p1 in self.map.iter() {
            map.remove(&p1);
            for p2 in &map {
                if is_square(&map, *p1, *p2) {
                    counter += 1;
                }
            }
        }
        counter
    }
}

fn is_square_strict(map: &HashSet<(usize, usize)>, entry: (usize, usize), i: usize) -> bool {
    map.contains(&(entry.0 - i, entry.1 - i))
        && map.contains(&(entry.0 - i, entry.1))
        && map.contains(&(entry.0, entry.1 - i))
}

fn is_square(map: &HashSet<(usize, usize)>, p1: (usize, usize), p2: (usize, usize)) -> bool {
    let diff = multiply_i((p2.0 as isize - p1.0 as isize, p2.1 as isize - p1.1 as isize));
    let side = add_vectors(p1, diff).zip(add_vectors(p2, diff));
    match side {
        Some((s1, s2)) => map.contains(&s1) && map.contains(&s2),
        _ => false,
    }
}

#[inline]
fn multiply_i(u: (isize, isize)) -> (isize, isize) {
    (-u.1, u.0)
}

#[inline]
fn add_vectors(p: (usize, usize), u: (isize, isize)) -> Option<(usize, usize)> {
    Some((p.0.checked_add_signed(u.0)?, p.1.checked_add_signed(u.1)?))
}

fn build_map(input: Vec<String>) -> HashSet<(usize, usize)> {
    let mut map = HashSet::new();
    for (i, row) in input.iter().enumerate() {
        for (j, c) in row.chars().enumerate() {
            if c == '#' {
                map.insert((i, j));
            }
        }
    }
    map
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
        assert_eq!(result, 5);
    }

    #[test]
    fn task_b() {
        let task = T::new(&format!("{DAY}"));
        let result = task.task_b();
        assert_eq!(result, 1880);
    }
}
