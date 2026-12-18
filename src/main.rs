use std::fs;

use lox::Scanner;

fn main() -> lox::Result<()> {
    let source = fs::read_to_string("./main.lox").expect("main.lox should exist");
    let scanner = Scanner::new(&source);

    for token in scanner {
        match token {
            Ok(token) => println!("{token:?}"),
            Err(err) => panic!("{err}"),
        }
    }

    Ok(())
}
