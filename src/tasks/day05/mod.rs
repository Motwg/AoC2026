mod microwave;
mod operation;

use crate::{shared, tasks::Task};
use microwave::Microwave;
use operation::Operation;
use std::collections::HashSet;

pub struct Day05 {
    operations: Vec<Operation>,
}
impl Task for Day05 {
    fn new(input: &str) -> Self {
        let lines = shared::read_file(input);
        let operations_str: Vec<&str> = lines.iter().next().unwrap().split(' ').collect();
        Self {
            operations: operations_str.iter().map(|t| Operation::new(t)).collect(),
        }
    }

    fn task_a(&self) -> i64 {
        let mut set = HashSet::new();
        let mut to_check = HashSet::from([0]);
        for _ in 0..3 {
            to_check = self.round(to_check);
            set.extend(to_check.iter().copied());
        }
        set.iter().sum()
    }

    fn task_b(&self) -> i64 {
        let mut set = HashSet::new();
        let mut to_check = HashSet::from([0]);
        for _ in 0..16 {
            to_check = self.round(to_check);
            set.extend(to_check.iter().copied());
        }
        set.iter().sum()
    }
}

impl Day05 {
    fn round(&self, to_check: HashSet<i64>) -> HashSet<i64> {
        let mut next_round = HashSet::new();
        for &number in &to_check {
            for op in &self.operations {
                let mut mv = Microwave::new(number);
                mv.perform(&op);
                let current = mv.get();
                if current.to_string().len() < 5 {
                    next_round.insert(current);
                }
            }
        }
        next_round
    }
}

#[cfg(test)]
mod tests {
    use super::Day05;
    use crate::tasks::Task;
    type T = Day05;
    const DAY: &str = "05";

    #[test]
    fn test_a() {
        let task = T::new(&format!("test{DAY}"));
        let result = task.task_a();
        assert_eq!(result, 4268);
    }

    #[test]
    fn task_a() {
        let task = T::new(&format!("{DAY}"));
        let result = task.task_a();
        assert_eq!(result, 26341);
    }

    #[test]
    fn test_b() {
        let task = T::new(&format!("test{DAY}"));
        let result = task.task_b();
        assert_eq!(result, 35332647);
    }

    #[test]
    fn task_b() {
        let task = T::new(&format!("{DAY}"));
        let result = task.task_b();
        assert_eq!(result, 40190719);
    }
}
