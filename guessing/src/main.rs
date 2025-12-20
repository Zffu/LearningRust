use std::{char::MAX, cmp::Ordering, io::{self, Read}};
use rand::Rng;

const MAX_GUESSES: i32 = 10;

/**
 * Game score
 */
struct game_score {
    won_games: i32,
    lost_games: i32,
    lowest_guesses: i32
}

impl game_score {
    fn get_total_games(&self) -> i32 {
        self.won_games + self.lost_games
    }

    fn print_stats(&self) {
        println!("-------------------------");
        println!("Won games: {}", self.won_games);
        println!("Lost games: {}", self.lost_games);
        println!("Total games: {}", self.get_total_games());

        if self.lowest_guesses > 0 {
            println!("Lowest guesses to find a number: {}", self.lowest_guesses);
        } 

        println!("-------------------------");
    }
}

fn main() {
    println!("Guess da number!");

    let mut score = game_score {
        won_games: 0,
        lost_games: 0,
        lowest_guesses: -1,
    };

    loop {

        score.print_stats();

        game_turn(&mut score);
    }
}

fn game_turn(game_inst: &mut game_score) {
    println!("Start of the round {}", game_inst.get_total_games() + 1);

    let number_to_guess: i32 = rand::thread_rng().gen_range(1..=100);

    let mut input: String = String::new();

    let mut guesses: i32 = 0;

    loop {
        guesses += 1;

        if guesses >= MAX_GUESSES {
            println!("Round lost! You took 10 or more guesses to find the number! The number was {number_to_guess}");

            game_inst.lost_games += 1;
            return;
        }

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

                game_inst.won_games += 1;

                if game_inst.lowest_guesses == -1 || game_inst.lowest_guesses > guesses {
                    game_inst.lowest_guesses = guesses;

                    println!("You have beaten your record! You found the number in {guesses} guesses!");
                }

                println!("You found number! Restarting a new round!");
                
                return;
            },
            Ordering::Greater => println!("Given number is greater!")
        }        
    }
}