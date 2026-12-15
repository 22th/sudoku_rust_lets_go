use std::io;
use std::cmp::Ordering;

use rand::prelude::*;

fn guessing_game() {
    println!("Guess the number!");
    
    let secret_number = rand::rng().random_range(0..=100);
    println!("{secret_number}");

    println!("Please input ur number");

    loop {
        let mut guess: String = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");
        
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("smol"),
            Ordering::Greater => println!("big"),
            Ordering::Equal => {
                println!("yayyyy");
                break;
            }
        }
    }
}
