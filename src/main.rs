#[path = "game/game.rs"]
mod game;
#[path = "game/filemanager.rs"]
mod fm;

use owo_colors::OwoColorize;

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
                "-about" | "-abt" => { println!("{0}\n", fm::load_file(std::path::Path::new("assets/about.tff")).bright_cyan().bold()); },
                "-v" | "-version" => { println!("{0:?}", env!("CARGO_PKG_VERSION").bright_cyan().bold()) },
                "-rules" => { println!("\n{0}\n", fm::load_file(std::path::Path::new("assets/rules.tff")).bright_cyan().bold()); }
                _ => { println!("{0}: {arg}","Unknown Argument".red()); }
            }
            break;
        }
    }
    else
    {
        game::start();
    }
}