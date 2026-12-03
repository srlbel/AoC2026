use std::{env, process};

mod days;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <number>", args[0]);
        process::exit(1);
    }

    let number: i32 = match args[1].parse() {
        Ok(num) => num,
        Err(_) => {
            eprintln!("Error: '{}' is not a valid number.", args[1]);
            process::exit(1);
        }
    };

    let _ = match number {
        1 => days::d1::solution(),
        2 => days::d2::solution(),
        3 => days::d3::solution(),
        _ => println!("{} not made yet!", number),
    };
}
