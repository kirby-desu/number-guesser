#[path = "game/game.rs"]
mod game;
#[path = "game/filemanager.rs"]
mod fm;

use std::env;

fn main()
{
    let arguments: Vec<String> = env::args().collect();


    if arguments.len() > 1
    {
        for arg in arguments.iter().skip(1)
        {
            match arg.as_str()
            {
                "-about" => { println!("Number Guesser - is a game where you have to guess a secret number from 0 to 100!\nA Game was written on Rust language. A Game tested on Windows x86-64, Rust(1.99.1) and Rust later(1.100.1)\n"); },
                "-v" | "-version" => { println!("{0:?}", env!("CARGO_PKG_VERSION")) },
                "-rules" => { println!("\n{0}\n", fm::load_file(std::path::Path::new("assets/rules.tff"))); }
                _ => { println!("Unknown Argument: {arg}"); }
            }
            break;
        }
    }
    else
    {
        game::start();
    }
}