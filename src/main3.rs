
use std::io;

fn main() {
    println!("Learning loop in Rust");

    let mut input = String::new();
    println!("Enter the value of input");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    loop1(input);
}

fn loop1(input: String) {
    let mut count = 0;

    loop {
        println!("Your input is {}", input);

        count += 1;

        if count > 5 {
            break;
        }
    }
}
