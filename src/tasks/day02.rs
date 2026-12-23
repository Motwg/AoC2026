use std::collections::HashMap;

use crate::{shared, tasks::Task};

pub struct Day02 {
    input: Vec<String>,
}
impl Task for Day02 {
    fn new(path: &str) -> Self {
        Self {
            input: shared::read_file(path),
        }
    }

    fn task_a(&self) -> i64 {
        let mut robot = Robot::default();
        self.input
            .iter()
            .next()
            .unwrap()
            .chars()
            .map(|c| robot.proceed(c))
            .sum()
    }

    fn task_b(&self) -> i64 {
        let rearranged = rearrange(self.input.iter().next().unwrap().clone());
        let mut robot = Robot::default();
        let diff = vec!['r', 'v', 'b', 'g', 'y', 'o'];
        diff.into_iter()
            .map(|c| {
                robot.proceed(c) + robot.proceed(c) * (*rearranged.get(&c).unwrap_or(&0) as i64 - 1)
            })
            .sum()
    }
}

pub(crate) fn rearrange(moves: String) -> HashMap<char, usize> {
    let mut counted: HashMap<char, usize> = HashMap::new();
    for c in moves.chars() {
        *counted.entry(c).or_insert(0) += 1;
    }
    counted
}

struct Robot {
    position: char,
    cycle: String,
}
impl Robot {
    pub(crate) fn proceed(&mut self, instruction: char) -> i64 {
        let advance = (self.cycle.find(instruction).unwrap() as i64
            - self.cycle.find(self.position).unwrap() as i64)
            .rem_euclid(self.cycle.len() as i64);
        match advance {
            0 => self.cycle.len() as i64,
            _ => {
                self.position = instruction;
                advance
            }
        }
    }
}

impl Default for Robot {
    fn default() -> Self {
        Self {
            position: 'r',
            cycle: String::from("roygbv"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Day02;
    use crate::tasks::Task;
    type T = Day02;
    const DAY: &str = "02";

    #[test]
    fn test_a() {
        let task = T::new(&format!("test{DAY}"));
        let result = task.task_a();
        assert_eq!(result, 37);
    }

    #[test]
    fn task_a() {
        let task = T::new(&format!("{DAY}"));
        let result = task.task_a();
        assert_eq!(result, 3505);
    }

    #[test]
    fn test_b() {
        let task = T::new(&format!("test{DAY}"));
        let result = task.task_b();
        assert_eq!(result, 55);
    }

    #[test]
    fn task_b() {
        let task = T::new(&format!("{DAY}"));
        let result = task.task_b();
        assert_eq!(result, 5869);
    }
}
