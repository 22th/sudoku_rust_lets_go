use core::num;
use std::io;
use std::cmp::Ordering;
use std::ops::ControlFlow::Continue;

use rand::prelude::*;

fn main() {
    println!("how big of a grid?");
    let mut border_inp: String = String::new();

    io::stdin()
        .read_line(&mut border_inp)
        .expect("failed to read");

    let border: usize = match border_inp.trim().parse() {
        Ok(num) => num,
        Err(_) => 9,
    };
    
    let mut grid_str: String = "0".repeat(border*border);
    dbg!(&grid_str.len());

    for number in 0..border {
        
        dbg!(number);
        let slice_start: usize = 0 + border * number;
        let slice_end: usize = 0 + border * (number + 1);
        grid_str.replace_range(&slice_end-1..slice_end, &number.to_string());
        dbg!(&slice_start);
        dbg!(&slice_end);
        let curr_slice = &grid_str[slice_start..slice_end];
        println!("{curr_slice}")
    }
    println!("{grid_str}")

}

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
