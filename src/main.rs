mod aocclient;
mod autosubmit;
mod day18;
mod day19;

use std::env;

fn main() {
    pretty_env_logger::init();
    log::info!("Advent of Code 2017 Solver");

    let client = aocclient::AocClient::new().expect("creating AoC client");
    if let Ok(cookie) = env::var("AOC_COOKIE") {
        client.set_cookie(&cookie);
    }
    match client.get_puzzle_input(19) {
        Ok(input) => {
            log::debug!("puzzle input: {input}");
            let answer = day19::solve_b(&input).unwrap();
            autosubmit::submit_with_cache(19, 1, answer.as_str(), |d, l, a| {
                client.submit_answer(d, l, a).unwrap()
            });
        }
        Err(e) => {
            log::error!("error: {e:#?}");
        }
    }
}
