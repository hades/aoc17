use std::error;
use std::fmt;
use std::sync::Arc;
use std::sync::RwLock;

use http::HeaderValue;
use log::debug;
use reqwest::Url;

/// Implements a CookieStore for the sole purpose of transmitting the Advent of Code
/// session cookie. Will not store any other cookies.
struct AocSessionCookieStore {
    // Needs to be Arc<RwLock<_>> because CookieStore must implement Send and Sync
    // https://docs.rs/reqwest/latest/reqwest/cookie/trait.CookieStore.html
    cookie: Arc<RwLock<Option<String>>>,
}

impl AocSessionCookieStore {
    fn new() -> AocSessionCookieStore {
        AocSessionCookieStore {
            cookie: Arc::new(None.into()),
        }
    }
}

impl reqwest::cookie::CookieStore for AocSessionCookieStore {
    fn set_cookies(&self, _cookie_headers: &mut dyn Iterator<Item = &HeaderValue>, _url: &Url) {}
    fn cookies(&self, _url: &Url) -> Option<HeaderValue> {
        match &*self.cookie.read().unwrap() {
            None => {
                debug!("AoC cookie has not been set");
                None
            },
            Some(cookie) => {
                match HeaderValue::from_str(format!("session={cookie}").as_str()) {
                    Ok(hv) => Some(hv),
                    Err(e) => {
                        debug!("failed to create HeaderValue from cookie string: {e}");
                        None
                    }
                }
            }
        }
    }
}

#[derive(Debug)]
pub enum Error {
    HttpError(reqwest::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "error") // TODO
    }
}

impl error::Error for Error {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match *self {
            Self::HttpError(ref e) => Some(e),
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Error {
        Error::HttpError(e)
    }
}

pub struct AocClient {
    base_url: String,
    cookie_store: Arc<AocSessionCookieStore>,
    client: reqwest::blocking::Client,
}

impl AocClient {
    pub fn new_with_base(base_url: &str) -> Result<AocClient, Error> {
        // We need to use an Arc here because reqwest::ClientBuilder requires an
        // Arc<C> of CookieStore:
        // https://docs.rs/reqwest/latest/reqwest/blocking/struct.ClientBuilder.html
        let cookie_store = Arc::new(AocSessionCookieStore::new());
        let client = reqwest::blocking::ClientBuilder::new()
            .user_agent("aoc17")
            .cookie_provider(cookie_store.clone())
            .build()?;
        Ok(AocClient {
            base_url: String::from(base_url),
            cookie_store,
            client,
        })
    }

    pub fn new() -> Result<AocClient, Error> {
        Self::new_with_base("https://adventofcode.com/")
    }

    pub fn get_puzzle_input(&self) -> Result<String, Error> {
        let url = self.base_url.clone() + "2017/day/18/input";
        let response = self.client.get(url).send()?;
        match response.error_for_status() {
            Ok(response) => Ok(response.text()?),
            Err(e) => Err(Error::HttpError(e)),
        }
    }

    pub fn set_cookie(&self, cookie: &str) {
        *self.cookie_store.cookie.write().unwrap() = Some(String::from(cookie));
    }
}

#[cfg(test)]
mod tests;
