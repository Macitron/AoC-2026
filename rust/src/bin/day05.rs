use crate::Button::{Backspace, Divide, Literal, Multiply, Octal, Replace};
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufReader, Read};

fn main() {
    let mut infile = BufReader::new(File::open("input/05").unwrap());
    let mut input = String::new();
    infile.read_to_string(&mut input).unwrap();

    let p1_answer = part1(&input);
    println!("Part 1: {p1_answer}");
}

#[derive(Debug, Copy, Clone)]
enum Button {
    Literal(char),
    Multiply(char),
    Divide(char),
    Replace { from: char, to: char },
    Octal,
    Backspace,
}

const fn ctoi(c: char) -> usize {
    c.to_digit(10).unwrap() as usize
}

fn vtoi(c: &[char]) -> usize {
    if c.is_empty() {
        return 0;
    }
    usize::from_ascii_bytes(c.iter().collect::<String>()).unwrap()
}

impl Button {
    fn from_text(text: &str) -> Self {
        if text == "oct" {
            return Octal;
        }
        if text == "bksp" {
            return Backspace;
        }

        let mut text_iter = text.chars();
        let first_char = text_iter.next().unwrap();
        if first_char == '*' {
            return Multiply(text_iter.next().unwrap());
        }
        if first_char == '/' {
            return Divide(text_iter.next().unwrap());
        }

        if text_iter.next().is_none() {
            return Literal(first_char);
        }

        // otherwise it's not length 1 and there was a second char, meaning '->'
        if text_iter.next().unwrap() == '>' {
            return Replace {
                from: first_char,
                to: text_iter.next().unwrap(),
            };
        }

        unreachable!()
    }

    fn apply_to(self, cur_num: &[char]) -> Vec<char> {
        eprintln!("Applying {self:?} to {cur_num:?}");
        match self {
            Literal(c) => {
                let mut new_num = cur_num.to_vec();
                new_num.push(c);
                new_num
            }
            Multiply(c) => {
                let product = vtoi(cur_num) * ctoi(c);
                product.to_string().chars().collect()
            }
            Divide(c) => {
                let quotient = vtoi(cur_num) / ctoi(c);
                quotient.to_string().chars().collect()
            }
            Replace { from, to } => cur_num
                .iter()
                .map(|&c| if c == from { to } else { c })
                .collect(),
            Octal => format!("{:o}", vtoi(cur_num)).chars().collect(),
            Backspace => {
                if cur_num.is_empty() || cur_num.len() == 1 {
                    return vec!['0'];
                }
                cur_num.iter().take(cur_num.len() - 1).copied().collect()
            }
        }
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    let mut buttons = vec![];

    let mut idx = 0;
    let input: Vec<char> = input.chars().collect();
    while idx < input.len() {
        let c = input[idx];
        if c == '[' {
            let start = idx + 1;
            while input[idx] != ']' {
                idx += 1;
            }
            let button_text = &input[start..idx];
            let button = Button::from_text(&String::from_iter(button_text));
            buttons.push(button);
        }

        idx += 1;
    }

    buttons
}

fn part1(buttons: &str) -> usize {
    let mut nums = HashSet::new();
    let buttons = parse_buttons(buttons);

    for &btn1 in &buttons {
        // push one button
        let num = vtoi(&btn1.apply_to(&['0']));
        eprintln!("Addin {num}");
        nums.insert(num);

        for &btn2 in &buttons {
            // push two buttons
            let num = btn2.apply_to(&btn1.apply_to(&['0']));
            eprintln!("Adding {num:?}");
            nums.insert(vtoi(&num));

            for &btn3 in &buttons {
                // push three buttons
                let num = btn3.apply_to(&btn2.apply_to(&btn1.apply_to(&['0'])));
                eprintln!("Adding {num:?}");
                nums.insert(vtoi(&num));
            }
        }
    }

    nums.iter().sum()
}
