use crate::{shared, tasks::Task};

pub struct Day05 {
    input: Vec<String>,
}
impl Task for Day05 {
    fn new(input: &str) -> Self {
        Self {
            input: shared::read_file(input),
        }
    }

    fn task_a(&self) -> i64 {
        todo!()
    }

    fn task_b(&self) -> i64 {
        todo!()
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
        assert_eq!(result, -1);
    }

    #[test]
    fn task_a() {
        let task = T::new(&format!("{DAY}"));
        let result = task.task_a();
        assert_eq!(result, -1);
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
