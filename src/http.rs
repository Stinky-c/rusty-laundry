use reqwest::header::{self, HeaderMap, HeaderValue};
use std::time::Duration;

const USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"),);
pub fn new() -> reqwest::Client {
    reqwest::Client::builder()
        .default_headers(default_headers())
        .connect_timeout(Duration::from_secs(10))
        .user_agent(USER_AGENT)
        .build()
        .expect("Unable to build HTTP client")
}

pub fn url(location_id: &str, room_id: &str) -> String {
    format!("https://mycscgo.com/api/v1/location/{location_id}/room/{room_id}/machines")
}
fn default_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );

    // headers.insert(
    //         header::USER_AGENT,
    //         // https://xkcd.com/221/
    //         // Maybe I use a custom one with contact info,
    //         HeaderValue::from_static("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"),
    // ).expect("Failed to insert into headers");

    headers
}
