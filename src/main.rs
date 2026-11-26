use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess a number");

    let secret_number = rand::rng().random_range(1..=100);

    println!("The secret number is: {secret_number}");

    loop {
        println!("Please input a guess : ");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read the line.");

        let guess: u32 = guess.trim().parse().expect("Please enter a number.");

        println!("You guessed : {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Equal => {
                println!("Correct!");
                break;
            }
            Ordering::Greater => println!("Too big!"),
            Ordering::Less => println!("Too small!"),
        }
    }
}
