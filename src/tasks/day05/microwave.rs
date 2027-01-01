use crate::tasks::day05::operation::{Button, Operation};

#[derive(Debug)]
pub(crate) struct Microwave {
    number: String,
}
impl Default for Microwave {
    fn default() -> Self {
        Self {
            number: String::from("0"),
        }
    }
}
impl Microwave {
    pub(crate) fn new(number: i64) -> Self {
        Microwave {
            number: number.to_string(),
        }
    }

    pub(crate) fn get(&self) -> i64 {
        i64::from_str_radix(self.number.as_str(), 10).unwrap_or(0)
    }

    pub(crate) fn perform(&mut self, operation: &Operation) {
        match operation.get() {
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
