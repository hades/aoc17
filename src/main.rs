mod aocclient;
mod day18;

use std::env;

fn main() {
    pretty_env_logger::init();
    log::info!("Advent of Code 2017 Solver");

    // Step 1. Get the puzzle input from AoC.
    let client = aocclient::AocClient::new().expect("creating AoC client");
    if let Ok(cookie) = env::var("AOC_COOKIE") {
        client.set_cookie(&cookie);
    }
    match client.get_puzzle_input() {
        Ok(input) => {
            log::debug!("puzzle input: {input}");
        },
        Err(e) => {
            log::error!("error: {e:#?}");
        },
    }

    // Step 2. Solve puzzle.
    // Step 3. Submit the puzzle result to AoC.

}
