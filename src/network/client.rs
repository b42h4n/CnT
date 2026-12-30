use super::protocol::*;
use std::net::SocketAddr;
use std::sync::mpsc as std_mpsc;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio::time::timeout;

#[derive(Debug)]
pub enum ClientEvent {
    Msg(ServerMsg),
    /// Соединения больше нет; строка объясняет причину.
    Failed(String),
}

pub struct ClientHandle {
    out: mpsc::UnboundedSender<ClientMsg>,
    pub events: std_mpsc::Receiver<ClientEvent>,
}

pub fn parse_address(s: &str) -> Result<SocketAddr, String> {
    match s.trim().parse::<SocketAddr>() {
        Ok(a) if a.port() != 0 => Ok(a),
        _ => Err("Неверный IP-адрес. Формат: 192.168.1.100:7777".into()),
    }
}

impl ClientHandle {
    pub fn connect(address: &str, name: &str) -> Result<Self, String> {
        let addr = parse_address(address)?;
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        let (out, out_rx) = mpsc::unbounded_channel();
        let (ev, events) = std_mpsc::channel();
        let name = clean_name(name);
        std::thread::spawn(move || {
            if let Some(reason) = rt.block_on(run(addr, name, out_rx, &ev)) {
                let _ = ev.send(ClientEvent::Failed(reason));
            }
        });
        Ok(ClientHandle { out, events })
    }
    pub fn input(&self, held: bool) {
        let _ = self.out.send(ClientMsg::Input { held });
    }
}
// Drop закрывает канал `out`, после чего сетевой поток отправляет Leave и завершается.

async fn run(
    addr: SocketAddr,
    name: String,
    mut out: mpsc::UnboundedReceiver<ClientMsg>,
    ev: &std_mpsc::Sender<ClientEvent>,
) -> Option<String> {
    let connect = timeout(Duration::from_secs(5), TcpStream::connect(addr));
    let stream = tokio::select! {
        r = connect => match r {
            Ok(Ok(s)) => s,
            Ok(Err(e)) => return Some(format!("Сервер недоступен: {e}")),
            Err(_) => return Some("Сервер недоступен: истекло время ожидания".into()),
        },
        _ = async { while out.recv().await.is_some() {} } => return None,
    };
    let _ = stream.set_nodelay(true);
    let (mut r, mut w) = stream.into_split();
    let lost = || Some("Соединение потеряно".to_string());
    if write_msg(
        &mut w,
        &ClientMsg::Hello {
            version: VERSION,
            name,
        },
    )
    .await
    .is_err()
    {
        return lost();
    }
    // Чтение в отдельной задаче: его нельзя прерывать посреди кадра.
    let tx = ev.clone();
    let mut reader = tokio::spawn(async move {
        loop {
            let msg = match timeout(Duration::from_secs(6), read_msg(&mut r, MAX_FROM_SERVER)).await
            {
                Ok(Ok(m)) => m,
                _ => return Some("Соединение потеряно".to_string()),
            };
            match msg {
                ServerMsg::Reject(Reject::Full) => return Some("Комната заполнена".into()),
                ServerMsg::Reject(Reject::Started) => return Some("Комната уже началась".into()),
                ServerMsg::Reject(Reject::Version) => return Some("Разные версии игры".into()),
                ServerMsg::Closed => return Some("Хост закрыл комнату".into()),
                ServerMsg::Pong => {}
                m => {
                    if tx.send(ClientEvent::Msg(m)).is_err() {
                        return None;
                    }
                }
            }
        }
    });
    let mut ping = tokio::time::interval(Duration::from_secs(1));
    let reason = loop {
        let msg = tokio::select! {
            r = &mut reader => return r.unwrap_or_else(|_| lost()),
            m = out.recv() => match m {
                Some(m) => m,
                None => {
                    let _ = write_msg(&mut w, &ClientMsg::Leave).await;
                    break None;
                }
            },
            _ = ping.tick() => ClientMsg::Ping,
        };
        if !matches!(
            timeout(Duration::from_secs(5), write_msg(&mut w, &msg)).await,
            Ok(Ok(()))
        ) {
            // Сервер мог успеть прислать причину до разрыва.
            return timeout(Duration::from_secs(1), reader)
                .await
                .ok()
                .and_then(Result::ok)
                .unwrap_or_else(lost);
        }
    };
    reader.abort();
    reason
}
