mod game;

use std::io;

use crate::game::{GameMap::GameMap, Player::Player};

fn main() {
    let game_map = GameMap::new();

    println!("| 1) Finland | 2) Sweden | 3) Norway | 4) Denmark |");
    println!("Choose your country: ");

    let mut syöte = String::new();

    io::stdin()
        .read_line(&mut syöte)
        .expect("Virhe luetessa syötevirtaa");

    let valinta: usize = syöte.trim().parse().expect("Error parsing choice");

    let player = Player::new(
        match game_map.get_country_by_name(match valinta {
            1 => "Finland",
            2 => "Sweden",
            3 => "Norway",
            4 => "Denmark",
            _ => "",
        }) {
            Some(country) => country.clone(),
            None => {
                println!("No such country. Exiting.");
                return;
            }
        },
    );

    loop {
        println!("| Inspection on your own nation? | y = yes | n = no |");

        syöte.clear();

        io::stdin()
            .read_line(&mut syöte)
            .expect("Virhe luetessa syötevirtaa");

        match syöte.trim() {
            "y" => player.inspect(),
            "n" => println!("The leader is confident. No inspection needed."),
            _ => println!("Unknown choice. Exiting."),
        };

        println!("| 1) Spy on a country | 0) Exit program |");

        syöte.clear();

        io::stdin()
            .read_line(&mut syöte)
            .expect("Virhe luetessa syötevirtaa");

        let valinta: u32 = syöte.trim().parse().expect("Error parsing choice");

        match valinta {
            0 => break,
            1 => {
                game_map.list_countries();

                syöte.clear();

                io::stdin()
                    .read_line(&mut syöte)
                    .expect("Virhe luetessa syötevirtaa");

                let choice: usize = match syöte.trim().parse() {
                    Ok(choice) => choice,
                    Err(_) => continue,
                };

                let choice = match game_map.get_country_by_index(if choice > 0 {
                    choice - 1
                } else {
                    println!("No such country.");
                    continue;
                }) {
                    Some(country) => country,
                    None => {
                        println!("No such country.");
                        continue;
                    }
                };

                if std::ptr::eq(choice, player.get_country()) {
                    println!("You can't spy on your own nation!");
                    continue;
                }
                println!("Espionage successful.");

                println!("Country information:");
                choice.print();
            }
            _ => println!("Invalid game input. Try again."),
        };
    }
}
