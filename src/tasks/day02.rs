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
        todo!()
    }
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
        assert_eq!(result, 11);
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
        assert_eq!(result, -1);
    }

    #[test]
    fn task_b() {
        let task = T::new(&format!("{DAY}"));
        let result = task.task_b();
        assert_eq!(result, -1);
    }
}
