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
        todo!()
    }

    fn task_b(&self) -> i64 {
        todo!()
    }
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
        assert_eq!(result, 186276);
    }

    #[test]
    fn task_a() {
        let task = T::new(&format!("{DAY}"));
        let result = task.task_a();
        assert_eq!(result, 164978112);
    }

    #[test]
    fn test_b() {
        let task = T::new(&format!("test{DAY}"));
        let result = task.task_b();
        assert_eq!(result, 193050);
    }

    #[test]
    fn task_b() {
        let task = T::new(&format!("{DAY}"));
        let result = task.task_b();
        assert_eq!(result, 115458408);
    }
}
