// Game.rs //
use rand::{self, RngExt};
use owo_colors::OwoColorize;

use std::io::{self, Write};
use std::cmp::Ordering;

pub fn start() {
    println!("{0} {2}. {1}\n","\n\u{00A9} Copyright 2026".white().bold(), "All rights reserved.".white().bold(), env!("CARGO_PKG_AUTHORS").white().bold());
    println!("{0}\n", "--- Guess a secret number between 0 and 100! ---".blue());

    game_main();
}


fn game_main() {
    let secret_number: u32 = rand::rng().random_range(0b0..=0b1100100);
    let mut buffer: String = String::new();
    let mut var: String = String::from("Type Your Number");

    loop {
        buffer.clear();

        print!("{0}: ", var.white().bold());
        io::stdout().flush().expect("Unable to flush!");
        io::stdin().read_line(&mut buffer).expect("Unable to read a line!");

        match buffer.as_str().trim().parse::<u32>()
        {
            Ok(value) => {
                if var != "Type Your Number"
                {
                    var = String::from("Type Your Number");
                }

                match value.cmp(&secret_number)
                {
                    Ordering::Equal => {
                        println!("{0}! {1}: {2}\n", "YOU WON".green(), "Secret number was".white(), secret_number.green());

                        print!("Press ENTER to exit: ");
                        io::stdout().flush().expect("Unable to flush!");
                        io::stdin().read_line(&mut buffer).expect("Unable to read a line!");

                        break;
                    },

                    _ if value.abs_diff(secret_number) <= 2 => {
                        println!("{0}\n", "AND...".bright_green().blink());
                        continue;
                    },
                    _ if value.abs_diff(secret_number) <= 5 => {
                        println!("{0}\n", "YOU'RE SO CLOSE TO WINNING".bright_green());
                        continue;
                    },
                    _ if value.abs_diff(secret_number) > 100 => {
                        println!("{0}\n","Bruh.. You've not seen the rules, don't you?".yellow().bold());
                        continue;
                    },

                    Ordering::Less => {
                        println!("{0}\n", "Higher!".white());
                        continue;
                    },
                    Ordering::Greater => {
                        println!("{0}\n", "Lower!".white());
                        continue;
                    }
                }
            }
            Err(_) => {
                println!("{0}\n", "Oops... looks like something went wrong!".red());
                var = String::from("Retype Your Number"); 
            }
        }
    }
}