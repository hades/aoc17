mod aocclient;

fn main() {
    pretty_env_logger::init();
    log::info!("Advent of Code 2017 Solver");

    // Step 1. Get the puzzle input from AoC.
    let input = aocclient::get_puzzle_input();

    log::debug!("puzzle input: {input}");

    // Step 2. Solve puzzle.
    // Step 3. Submit the puzzle result to AoC.

}
