use std::sync::Arc;
use http::Uri;
use http::uri::Parts;

pub fn get_puzzle_input_with_base(base_url: &str) -> String {
    let cookie_store = Arc::new(reqwest::cookie::Jar::default());
    let client = reqwest::blocking::ClientBuilder::new()
        .user_agent("aoc17")
        .cookie_provider(cookie_store)
        .build()
        .unwrap(); // TODO: handle errors
    let url = String::from(base_url) + "2017/day/18/input";
    let response = client.get(url)
        .send()
        .unwrap(); // TODO: handle errors
    assert!(response.status().is_success());
    response
        .text()
        .unwrap() // TODO: handle errors
}

pub fn get_puzzle_input() -> String {
    get_puzzle_input_with_base("https://adventofcode.com/")
}

#[cfg(test)]
mod tests;
