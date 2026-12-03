use std::io::prelude::*;
use std::str::FromStr;

pub fn read_line() -> String {
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line).unwrap();
    line
}

pub fn read_lines() -> impl Iterator<Item = String> {
    std::io::stdin().lock().lines().map(Result::unwrap)
}

pub fn parse_lines<T: FromStr>() -> impl Iterator<Item = T> {
    read_lines().map(|line| {
        line.parse()
            .unwrap_or_else(|_| panic!("Failed to parse line {line:?}"))
    })
}
