use std::collections::{BTreeMap, HashMap};

use crate::{shared, tasks::Task};

pub struct Day04 {
    input: Vec<String>,
}
impl Task for Day04 {
    fn new(input: &str) -> Self {
        Self {
            input: shared::read_file(input),
        }
    }

    fn task_a(&self) -> i64 {
        let words: Vec<Barcode> = self.input.iter().map(|s| Barcode::new(s)).collect();
        words.iter().map(|w| w.reduce().unwrap_or(1)).sum::<usize>() as i64
    }

    fn task_b(&self) -> i64 {
        Barcode::new(&self.input.join("")).reduce().unwrap_or(1) as i64
    }
}

#[derive(Debug)]
struct Barcode {
    code: BTreeMap<usize, char>,
    length: usize,
}
impl Barcode {
    pub(crate) fn new(string: &String) -> Self {
        let map: BTreeMap<usize, char> =
            BTreeMap::from_iter(string.chars().enumerate().filter(|(_, c)| *c != '?'));

        Self {
            code: map,
            length: string.len(),
        }
    }

    pub(crate) fn is_reducable(&self, modulo: usize) -> bool {
        let mut map = HashMap::new();
        for (k, v) in &self.code {
            let rem = k % modulo;
            let prev = map.insert(rem, v);
            match prev {
                Some(c) => {
                    if &c == map.get(&rem).unwrap() {
                        continue;
                    }
                    return false;
                }
                None => continue,
            }
        }
        true
    }

    pub(crate) fn reduce(&self) -> Option<usize> {
        for modulo in 1..=self.length {
            if self.is_reducable(modulo) {
                return Some(modulo);
            }
        }
        panic!("Lim of check seems to be wrong")
    }
}

#[cfg(test)]
mod tests {
    use super::Day04;
    use crate::tasks::{Task, day04::Barcode};
    type T = Day04;
    const DAY: &str = "04";

    #[test]
    fn reducability() {
        let barcode = Barcode::new(&String::from("??bg?v??"));
        let failure = barcode.is_reducable(3);
        let success = barcode.is_reducable(4);
        assert!(!failure);
        assert!(success);
    }

    #[test]
    fn test_a() {
        let task = T::new(&format!("test{DAY}"));
        let result = task.task_a();
        assert_eq!(result, 16);
    }

    #[test]
    fn task_a() {
        let task = T::new(&format!("{DAY}"));
        let result = task.task_a();
        assert_eq!(result, 8076);
    }

    #[test]
    fn test_b() {
        let task = T::new(&format!("test{DAY}"));
        let result = task.task_b();
        assert_eq!(result, 29);
    }

    #[test]
    fn task_b() {
        let task = T::new(&format!("{DAY}"));
        let result = task.task_b();
        assert_eq!(result, 1520);
    }
}
