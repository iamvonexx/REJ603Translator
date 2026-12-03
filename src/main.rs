use std::cmp::Ordering;
use std::io;
use system_pause::{pause, pause_for_time};

use rand::prelude::*;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);

    let mut loop_count = 0;

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        loop_count +=1;

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You won in {loop_count} tries!");
                pause!("Press Enter to quit!");
                pause_for_time!(5, "Good Bye! I will close in {} seconds.");
                break;
            }
        }
    }
}
