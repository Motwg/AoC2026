pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;

pub trait Task {
    fn new(path: &str) -> Self;
    fn task_a(&self) -> i64;
    fn task_b(&self) -> i64;
}
