use std::{
    collections::{BTreeSet, HashSet},
    fmt,
    iter::repeat_n,
};

use itertools::Itertools;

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
        let operations_str: Vec<&str> = self.input.iter().next().unwrap().split(' ').collect();
        let operations: Vec<Operation> = operations_str.iter().map(|t| Operation::new(t)).collect();
        let mut screen = Screen::default();
        let mut set = BTreeSet::new();
        for permutation in repeat_n(&operations, 3).multi_cartesian_product() {
            for op in &permutation {
                screen.press(op);
                set.insert(screen.get());
                print!("{} ", screen.get())
            }
            println!("{:?}", permutation);
            screen.reset();
        }
        println!("{set:?}");
        set.iter().sum()
    }

    fn task_b(&self) -> i64 {
        let operations_str: Vec<&str> = self.input.iter().next().unwrap().split(' ').collect();
        let operations: Vec<Operation> = operations_str.iter().map(|t| Operation::new(t)).collect();

        let mut screen = Screen::default();
        let mut set = BTreeSet::new();
        // for permutation in repeat_n(&operations, 3).multi_cartesian_product() {
        //     for op in &permutation {
        //         screen.press(op);
        //         set.insert(screen.get());
        //         print!("{} ", screen.get())
        //     }
        //     println!("{:?}", permutation);
        //     screen.reset();
        // }
        // println!("{set:?}");
        set.iter().sum()
    }
}

#[derive(Debug)]
enum Button {
    Backspace,
    Octal,
    Append(char),
    Multiply(u32),
    Divide(u32),
    Replace(char, char),
}

struct Operation {
    repr: String,
    button: Button,
}
impl Operation {
    fn new(text: &str) -> Self {
        let s = text.strip_circumfix("[", "]").expect("No text on button");
        let button = match s {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            content if content.contains('*') => {
                Button::Multiply(content.chars().last().unwrap().to_digit(10).unwrap())
            }
            content if content.contains('/') => {
                Button::Divide(content.chars().last().unwrap().to_digit(10).unwrap())
            }
            content if content.contains("->") => Button::Replace(
                content.chars().next().unwrap(),
                content.chars().last().unwrap(),
            ),
            digit if digit.len() == 1 => Button::Append(digit.chars().next().unwrap()),
            _ => panic!("Button not implemented"),
        };
        Operation {
            repr: String::from(text),
            button,
        }
    }
}
impl fmt::Debug for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.repr)
    }
}

#[derive(Debug)]
struct Screen {
    number: String,
}
impl Default for Screen {
    fn default() -> Self {
        Self {
            number: String::from("0"),
        }
    }
}
impl Screen {
    fn get(&self) -> i64 {
        i64::from_str_radix(self.number.as_str(), 10).unwrap_or(0)
    }

    fn reset(&mut self) {
        self.number = String::from("0");
    }

    fn press(&mut self, operation: &Operation) {
        match operation.button {
            Button::Backspace => {
                self.number = self
                    .number
                    .get(0..(std::cmp::max(1, self.number.len()) - 1))
                    .unwrap()
                    .to_string()
            }
            Button::Octal => {
                self.number = format!("{:o}", self.get());
            }
            Button::Append(c) => self.number.push(c),
            Button::Multiply(uint) => self.number = (self.get() * i64::from(uint)).to_string(),
            Button::Divide(uint) => {
                self.number = self.get().div_euclid(i64::from(uint)).to_string()
            }
            Button::Replace(from, to) => self.number = self.number.replace(from, &to.to_string()),
        }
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
