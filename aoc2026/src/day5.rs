use std::collections::HashSet;

#[derive(Debug)]
enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

fn parse_button(token: &str) -> Button {
    let inner = &token[1..token.len() - 1]; // Remove the brackets
    if inner == "oct" {
        return Button::Oct;
    } else if inner == "bksp" {
        return Button::Bksp;
    } else if let Some(rest) = inner.strip_prefix('*') {
        return Button::Mul(rest.parse().unwrap());
    } else if let Some(rest) = inner.strip_prefix('/') {
        return Button::Div(rest.parse().unwrap());
    } else if let Some((a, b)) = inner.split_once("->") {
        return Button::Replace(a.to_string(), b.to_string());
    } else {
        return Button::Append(inner.parse().unwrap());
    }
}

fn apply(button: &Button, display: u64) -> u64 {
    match button {
        Button::Append(n) => format!("{}{}", display, n).parse().unwrap(),
        Button::Mul(n) => display * n,
        Button::Div(n) => display / n,
        Button::Replace(a, b) => display.to_string().replace(a, b).parse().unwrap(),
        Button::Oct => format!("{:o}", display).parse().unwrap(),
        Button::Bksp => display / 10, // Remove the last digit
    }
}

pub fn run() {
    let _input1 = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    let _input2 = "[*9] [oct] [1->9] [bksp] [/2] [9] [0->6] [4] [*5]";

    let mut buttons = Vec::new();
    for token in _input2.split_whitespace() {
        buttons.push(parse_button(token));
    }

    let mut reachable: HashSet<u64> = HashSet::new();
    reachable.insert(0);

    for round in 1..=3 {
        let mut next = reachable.clone();
        for value in &reachable {
            for button in &buttons {
                next.insert(apply(button, *value));
            }
        }
        reachable = next;
        println!("{}: {}", round, reachable.len());
    }

    let sum: u64 = reachable.iter().sum();
    println!("sum: {}", sum);
}
