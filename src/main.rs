use std::fs;

use lox::Scanner;

fn main() {
    let source = fs::read_to_string("./main.lox").expect("main.lox should exist");
    let scanner = Scanner::new(&source);

    for token in scanner {
        println!("{token:?}");
    }
}
