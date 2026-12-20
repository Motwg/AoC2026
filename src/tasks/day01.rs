use std::collections::HashMap;

use crate::{shared, tasks::Task};

pub struct Day01 {
    input: Vec<String>,
}
impl Task for Day01 {
    fn new(input: &str) -> Self {
        Self {
            input: shared::read_file(input),
        }
    }

    fn task_a(&self) -> i64 {
        self.input
            .iter()
            .map(|s| s.parse::<i32>().expect("It's not a i32 value"))
            .collect::<counter::Counter<_>>()
            .k_most_common_ordered(3)
            .into_iter()
            .map(|(x, _)| i64::from(x))
            .product()
    }

    fn task_b(&self) -> i64 {
        let keys: Vec<i32> = self
            .input
            .iter()
            .map(|s| s.parse::<i32>().expect("It's not a i32 value"))
            .collect();
        let mut count: HashMap<i32, usize> = HashMap::new();
        for k in keys {
            *count.entry(k).or_insert(0) += 1;
        }
        let mut least_common: Vec<(&usize, &i32)> = count.iter().map(|(k, v)| (v, k)).collect();
        least_common.sort_unstable();
        least_common
            .into_iter()
            .take(3)
            .map(|(_, &v)| v as i64)
            .product::<i64>()
    }
}

#[cfg(test)]
mod tests {
    use super::Day01;
    use crate::tasks::Task;
    type T = Day01;
    const DAY: &str = "01";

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
