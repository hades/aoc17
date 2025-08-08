use httptest::Expectation;
use httptest::Server;
use httptest::ServerPool;
use httptest::matchers::any;
use httptest::responders::status_code;

use super::*;

static SERVER_POOL: ServerPool = ServerPool::new(2);

fn server_url(server: &Server) -> String {
    let url = server.url("/");
    let scheme = url.scheme().unwrap();
    let authority = url.authority().unwrap();
    format!("{scheme}://{authority}/")
}

#[test]
fn test_success() {
    let server = SERVER_POOL.get_server();
    server.expect(Expectation::matching(any()).respond_with(status_code(200)));
    let client = AocClient::new_with_base(server_url(&server).as_str()).expect("creating AoC client");
    assert_eq!(client.get_puzzle_input().expect("getting input"), "");
}
