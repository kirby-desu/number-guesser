// Game.rs //
use rand::{self, RngExt};

use std::io::{self, Write};
use std::cmp::Ordering;

pub fn start() {
    println!("\n\u{00A9} Copyright 2026 {0}. All rights reserved.\n", env!("CARGO_PKG_AUTHORS"));
    println!("--- Guess a secret number between 0 and 100! ---\n");

    game_main();
}


fn game_main() {
    let secret_number: u32 = rand::rng().random_range(0b0..=0b1100100);
    let mut buffer: String = String::new();
    let mut var: String = String::from("Type Your Number");

    loop {
        buffer.clear();

        print!("{var}: ");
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
                        println!("YOU WON! Secret number was: {secret_number}\n");

                        print!("Press ENTER to exit: ");
                        io::stdout().flush().expect("Unable to flush!");
                        io::stdin().read_line(&mut buffer).expect("Unable to read a line!");

                        break;
                    },

                    _ if value.abs_diff(secret_number) <= 2 => {
                        println!("AND...\n");
                        continue;
                    },
                    _ if value.abs_diff(secret_number) <= 5 => {
                        println!("YOU'RE SO CLOSE TO WINNING!\n");
                        continue;
                    },
                    _ if value.abs_diff(secret_number) > 100 => {
                        println!("Bruh.. You've not seen the rules, don't you?\n");
                        continue;
                    },

                    Ordering::Less => {
                        println!("Higher!\n");
                        continue;
                    },
                    Ordering::Greater => {
                        println!("Lower!\n");
                        continue;
                    }
                }
            }
            Err(_) => {
                println!("Oops... looks like something went wrong!\n");
                var = String::from("Retype Your Number"); 
            }
        }
    }
}