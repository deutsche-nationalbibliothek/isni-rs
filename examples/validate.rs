use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

use isni::Isni;

fn main() {
    let file = File::open(env::args().nth(1).unwrap()).unwrap();
    let reader = BufReader::new(file);
    let mut iter = reader.lines();
    let mut count = 0;

    while let Some(Ok(ref line)) = iter.next() {
        if Isni::new(line).is_err() {
            eprintln!("{line}");
            count += 1;
        }
    }

    println!("{count}");
}
