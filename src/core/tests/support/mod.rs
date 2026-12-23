use quota_rim_core::vault::SecretVault;
use reqwest::{Client, StatusCode};
use serde_json::Value;
use std::{collections::HashMap, sync::Mutex};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

const CHUNK: usize = 4096;
const HEAD_END: &str = "\r\n\r\n";

pub type Reply = (StatusCode, Value);

pub fn ok(body: Value) -> Reply {
    (StatusCode::OK, body)
}

pub fn client() -> Client {
    Client::builder().no_proxy().build().unwrap()
}

#[derive(Default)]
pub struct FakeVault(Mutex<HashMap<String, String>>);

impl SecretVault for FakeVault {
    fn read(&self, name: &str) -> Result<Option<String>, &'static str> {
        Ok(self.0.lock().unwrap().get(name).cloned())
    }
    fn write(&self, name: &str, secret: &str) -> Result<(), &'static str> {
        self.0.lock().unwrap().insert(name.into(), secret.into());
        Ok(())
    }
}

pub async fn server(replies: Vec<Reply>) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        let mut requests = Vec::new();
        for (status, body) in replies {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            let mut chunk = [0; CHUNK];
            loop {
                let size = stream.read(&mut chunk).await.unwrap();
                assert_ne!(size, 0);
                request.extend_from_slice(&chunk[..size]);
                let input = String::from_utf8_lossy(&request);
                if let Some((headers, payload)) = input.split_once(HEAD_END) {
                    let length = headers
                        .lines()
                        .find_map(|s| {
                            s.to_lowercase()
                                .strip_prefix("content-length: ")?
                                .parse::<usize>()
                                .ok()
                        })
                        .unwrap_or_default();
                    if payload.len() >= length {
                        break;
                    }
                }
            }
            requests.push(String::from_utf8(request).unwrap().to_lowercase());
            let json = body.to_string();
            let response = format!(
                "HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close{HEAD_END}{json}",
                status,
                json.len()
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        }
        requests
    });
    (endpoint, task)
}
