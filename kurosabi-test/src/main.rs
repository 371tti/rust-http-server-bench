use std::io::Result;

use kurosabi::{http::HttpMethod, server::tokio::KurosabiTokioServerBuilder};

#[tokio::main]
async fn main() -> Result<()> {
    let server = KurosabiTokioServerBuilder::default()
        .bind([127, 0, 0, 1])
        .port(3003)
        .router_and_build(|conn| async move {
            match conn.req.method() {
                HttpMethod::GET => match conn.path_segs().as_ref() {
                    // GET /hello
                    ["hello"] => conn.text_body("hello"),
                    _ => conn.set_status_code(404u16).no_body(),
                },
                // GET以外を405
                _ => conn.set_status_code(405u16).no_body(),
            }
        },
    );
    server.run().await
}