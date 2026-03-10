// src/main.rs
use bytes::Bytes;
use http_body_util::Full;
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;

type ResBody = Full<Bytes>;

async fn handle(req: Request<Incoming>) -> Result<Response<ResBody>, hyper::Error> {
    match (req.method(), req.uri().path()) {
        (&Method::GET, "/hello") => {
            Ok(Response::new(Full::new(Bytes::from_static(b"hello"))))
        }
        _ => {
            let mut res = Response::new(Full::new(Bytes::from_static(b"not found")));
            *res.status_mut() = StatusCode::NOT_FOUND;
            Ok(res)
        }
    }
}

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:3002").await.unwrap();

    loop {
        let (stream, _) = listener.accept().await.unwrap();
        let io = TokioIo::new(stream);

        tokio::spawn(async move {
            if let Err(err) = http1::Builder::new()
                .serve_connection(io, service_fn(handle))
                .await
            {
                eprintln!("server error: {err}");
            }
        });
    }
}