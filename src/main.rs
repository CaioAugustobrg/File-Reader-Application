use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let args: Vec<String> = env::args().collect();

    let file = File::open(&args[1]);
    match file {
        Ok(file) => {
            let reader = BufReader::new(file);

            for line in reader.lines() {
               
               match line {
                   Ok(line) => println!("{:?}", line),
                   Err(err) => println!("Error reading line: {}", err)
               }

            }
        }
        Err(err) => match err.kind() {
            std::io::ErrorKind::NotFound => {
                panic!("File not found: {}", err)
            }
            _ => {
                panic!("Error opening file: {}", err)
            }
        },
    }
}
