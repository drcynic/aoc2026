use std::{collections::HashSet, fs};

#[derive(Debug)]
enum Button {
    Value(u64),
    Mul(u64),
    Div(u64),
    Replace(u64, u64),
    Bksp,
    Oct,
}

impl Button {
    fn press(&self, display: &str) -> String {
        match self {
            Button::Value(value) => {
                if display == "0" {
                    value.to_string()
                } else {
                    format!("{}{}", display, value.to_string())
                }
            }
            Button::Mul(value) => format!("{}", display.parse::<u64>().unwrap() * value),
            Button::Div(value) => format!("{}", display.parse::<u64>().unwrap() / value),
            Button::Replace(old, new) => display.replace(&old.to_string(), &new.to_string()),
            Button::Bksp => {
                if display.len() == 1 {
                    "0".to_string()
                } else {
                    display[..display.len() - 1].to_string()
                }
            }
            Button::Oct => format!("{:o}", display.parse::<u64>().unwrap()),
        }
    }
}

fn main() {
    let buttons = "[9] [*9] [/2] [1->9] [oct] [bksp]"
        .trim()
        .split_whitespace()
        .map(|entry| match &entry[1..2] {
            "b" => Button::Bksp,
            "o" => Button::Oct,
            "*" => Button::Mul(entry[2..3].parse::<u64>().unwrap()),
            "/" => Button::Div(entry[2..3].parse::<u64>().unwrap()),
            _ => {
                if &entry[2..3] == "]" {
                    Button::Value(entry[1..2].parse::<u64>().unwrap())
                } else {
                    Button::Replace(entry[1..2].parse::<u64>().unwrap(), entry[4..5].parse::<u64>().unwrap())
                }
            }
        })
        .collect::<Vec<_>>();

    let mut found = HashSet::new();
    dfs(&buttons, "0", &mut 1, &mut found);
    let part1 = found.iter().sum::<u64>();
    println!("part1: {:?}", part1);

    let mut found = HashSet::new();
    dfs2(&buttons, "0", &mut found);
    let part2 = found.iter().map(|e| e.parse::<u64>().unwrap()).sum::<u64>();
    println!("part2: {:?}", part2);
}

fn dfs(buttons: &[Button], display: &str, depth: &mut u64, found: &mut HashSet<u64>) {
    if *depth == 4 {
        found.insert(display.parse::<u64>().unwrap());
        return;
    }

    for button in buttons {
        let new_display = button.press(display);
        *depth += 1;
        dfs(buttons, &new_display, depth, found);
        *depth -= 1;
    }
}

fn dfs2(buttons: &[Button], display: &str, found: &mut HashSet<String>) {
    if found.contains(display) {
        return;
    }

    found.insert(display.to_string());
    for button in buttons {
        let new_display = button.press(display);
        if new_display.len() > 4 {
            continue;
        }
        dfs2(buttons, &new_display, found);
    }
}
