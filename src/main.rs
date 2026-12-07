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
                "-about" | "-abt" => { println!("{0}\n", fm::load_file(std::path::Path::new("assets/about.tff"))); },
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