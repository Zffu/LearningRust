use std::{cmp::Ordering, io::{self, Read}};
use rand::Rng;

/**
 * Game score
 */
struct game_score {
    won_games: i32,
    lost_games: i32,
    lowest_guesses: i32
}

fn main() {
    println!("Guess da number!");

    game_turn();
}

fn game_turn() {
    println!("Start of a new round!");

    let number_to_guess: i32 = rand::thread_rng().gen_range(1..=100);

    let mut input: String = String::new();

    loop {
        println!("Enter your number");

        input.clear();

        io::stdin()
            .read_line(&mut input)
            .expect("Couldn't read your input somehow!");

        let guess: i32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed {guess}");

        match guess.cmp(&number_to_guess) {
            Ordering::Less => println!("Given number is lower!"),
            Ordering::Equal => {
                println!("You found number! Restarting a new round!");
                
                game_turn();
                return;
            },
            Ordering::Greater => println!("Given number is greater!")
        }        
    }
}