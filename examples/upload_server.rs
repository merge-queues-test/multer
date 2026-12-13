use std::{convert::Infallible, net::SocketAddr};

use bytes::Bytes;
use futures_util::StreamExt;
use http_body_util::{BodyStream, Full};
use hyper::{body::Incoming, header::CONTENT_TYPE, Request, Response, StatusCode};
use multer::Multipart;
use tokio::io::AsyncWriteExt;

// Saves every uploaded file under ./uploads, keeping the client's file name.
async fn handle(req: Request<Incoming>) -> Result<Response<Full<Bytes>>, Infallible> {
    let boundary = req
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|ct| ct.to_str().ok())
        .and_then(|ct| multer::parse_boundary(ct).ok());
    let Some(boundary) = boundary else {
        return Ok(Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body(Full::from("BAD REQUEST"))
            .unwrap());
    };
    match save_uploads(req.into_body(), boundary).await {
        Ok(saved) => Ok(Response::new(Full::from(format!("saved {saved} file(s)")))),
        Err(err) => Ok(Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Full::from(err.to_string()))
            .unwrap()),
    }
}

async fn save_uploads(body: Incoming, boundary: String) -> Result<usize, Box<dyn std::error::Error + Send + Sync>> {
    let body_stream = BodyStream::new(body)
        .filter_map(|result| async move { result.map(|frame| frame.into_data().ok()).transpose() });
    let mut multipart = Multipart::new(body_stream, boundary);
    let mut saved = 0;
    while let Some(mut field) = multipart.next_field().await? {
        let Some(file_name) = field.file_name().map(str::to_owned) else { continue };
        let path = format!("uploads/{}", file_name);
        let mut file = tokio::fs::File::create(&path).await?;
        while let Some(chunk) = field.chunk().await? {
            file.write_all(&chunk).await?;
        }
        saved += 1;
    }
    Ok(saved)
}

#[tokio::main]
async fn main() {
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    let service = hyper::service::service_fn(handle);
    loop {
        let (socket, _) = listener.accept().await.unwrap();
        let socket = hyper_util::rt::TokioIo::new(socket);
        tokio::spawn(async move {
            if let Err(e) = hyper::server::conn::http1::Builder::new().serve_connection(socket, service).await {
                eprintln!("server error: {}", e);
            }
        });
    }
}
