use rand::{self, RngExt};
use std::io::{self, Write};

use owo_colors::{self, OwoColorize};

pub fn game_start()
{
    println!("{0}", "\n\u{00A9} Copyright 2026 WoW64 Entertainment. All rights reserved.\n".white().bold().underline());
    println!("{0}", "--- Number Guesser, the game!\nYou need to guess a number from 0 to 100! ---\n".blue());

    game_loop();
}

fn game_loop()
{
    let number_to_guess = rand::rng().random_range(0b0..=0b1100100);
    let mut buff = String::new();
    let mut attempts: i8 = 10;

    loop // Eternal loop, `break` is required here
    {
        if attempts <= 0
        {
            println!("{0}\n{1}: {2}\n\n", "Oops... No attempts left!".yellow(), "Attempts left".white().bold(), attempts.cyan());

            // Pause after break //
            print!("{0}", "Press ENTER to exit: ".white().bold());
            io::stdout().flush().expect("Unable to flush!");
            io::stdin()
                .read_line(&mut buff)
                .expect("Couldn't to read a line!");
             // End //
            
            break;
        }
        buff.clear();

        // Input //
        print!("Type Number(Attempts left: {attempts}): ");
        io::stdout().flush().expect("Unable to flush!");
        io::stdin()
            .read_line(&mut buff)
            .expect("Unable to read a line!");
        // END //
        
        match buff.as_str().trim().parse::<i32>()
        {
            Ok(value) => {
                if value > number_to_guess
                {
                    attempts -= 1;
                    println!("{0}\n{1}: {2}\n", "Your number is too high!".red(), "Attempts left".white().bold(), attempts.cyan());
                    continue;
                }
                else if value < number_to_guess
                {
                    attempts -= 1;
                    println!("{0}\n{1}: {2}\n", "Your number is too low!".red(), "Attempts left".white().bold(), attempts.cyan());
                    continue;
                }
                else
                {
                    println!("{0}: {1}\n", "You won! The number was".green().bold(), number_to_guess.white().bold());
                    
                    // Pause after break //
                    print!("{0}", "Press ENTER to exit: ".white().bold());
                    io::stdout().flush().expect("Unable to flush!");
                    io::stdin()
                        .read_line(&mut buff)
                        .expect("Couldn't to read a line!");
                    // End //

                    break;
                }
            },
            Err(_) => { println!("{0}\n", "Hey! It's not a number, isn't it?".red().bold()); attempts -= 2; continue;},
        }
    }
}