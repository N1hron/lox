use std::fs;

use lox::scanner::Scanner;

fn main() {
    let source = fs::read_to_string("./main.lox").expect("main.lox should exist");
    let scanner = Scanner::new(&source);

    for result in scanner {
        match result {
            Ok(token) => println!("{token:?}"),
            Err(err) => panic!("{err}"),
        }
    }
}
