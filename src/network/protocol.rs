//! Кадр: 4 байта длины (big endian) + JSON. Размер ограничен до выделения памяти.
use crate::game::Snapshot;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::io;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub const VERSION: u32 = 1;
pub const MAX_FROM_CLIENT: usize = 512;
pub const MAX_FROM_SERVER: usize = 8 * 1024;

#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub enum ClientMsg {
    Hello { version: u32, name: String },
    Input { held: bool },
    Ping,
    Leave,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub enum Reject {
    Full,
    Started,
    Version,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ServerMsg {
    Welcome {
        seat: u8,
        max: u8,
    },
    Lobby {
        names: Vec<Option<String>>,
    },
    Start {
        seat: u8,
        names: Vec<Option<String>>,
    },
    State(Snapshot),
    Reject(Reject),
    Closed,
    Pong,
}

pub fn clean_name(name: &str) -> String {
    let n: String = name.chars().filter(|c| !c.is_control()).take(16).collect();
    let n = n.trim();
    if n.is_empty() {
        "Игрок".into()
    } else {
        n.into()
    }
}

pub async fn write_msg<W: AsyncWrite + Unpin, T: Serialize>(w: &mut W, msg: &T) -> io::Result<()> {
    let body = serde_json::to_vec(msg)?;
    let mut frame = (body.len() as u32).to_be_bytes().to_vec();
    frame.extend(body);
    w.write_all(&frame).await
}

pub async fn read_msg<R: AsyncRead + Unpin, T: DeserializeOwned>(
    r: &mut R,
    max: usize,
) -> io::Result<T> {
    let len = r.read_u32().await? as usize;
    if len == 0 || len > max {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "недопустимый размер сообщения",
        ));
    }
    let mut body = vec![0; len];
    r.read_exact(&mut body).await?;
    serde_json::from_slice(&body).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}
