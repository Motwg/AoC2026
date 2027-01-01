use std::fmt;

#[derive(Debug)]
pub(crate) enum Button {
    Backspace,
    Octal,
    Append(char),
    Multiply(u32),
    Divide(u32),
    Replace(char, char),
}
impl Clone for Button {
    fn clone(&self) -> Self {
        match self {
            Self::Backspace => Self::Backspace,
            Self::Octal => Self::Octal,
            Self::Append(arg0) => Self::Append(arg0.clone()),
            Self::Multiply(arg0) => Self::Multiply(arg0.clone()),
            Self::Divide(arg0) => Self::Divide(arg0.clone()),
            Self::Replace(arg0, arg1) => Self::Replace(arg0.clone(), arg1.clone()),
        }
    }
}

pub(crate) struct Operation {
    repr: String,
    button: Button,
}
impl Operation {
    pub(crate) fn new(text: &str) -> Self {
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

    pub(crate) fn get(&self) -> Button {
        self.button.clone()
    }
}
impl fmt::Debug for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.repr)
    }
}
