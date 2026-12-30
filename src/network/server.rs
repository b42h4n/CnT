use super::lobby::Lobby;
use super::protocol::*;
use crate::game::Snapshot;
use std::collections::HashMap;
use std::sync::mpsc as std_mpsc;
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::timeout;

const READ_TIMEOUT: Duration = Duration::from_secs(6);
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_CONNECTIONS: usize = 16;

pub enum Command {
    Start,
    State(Box<Snapshot>),
    Stop,
}

#[derive(Debug)]
pub enum HostEvent {
    Lobby(Vec<Option<String>>),
    Started(Vec<Option<String>>),
    Input { seat: usize, held: bool },
    Left(usize),
}

enum ConnEvent {
    Msg(u64, ClientMsg),
    Gone(u64),
}

struct Conn {
    seat: Option<usize>,
    tx: mpsc::Sender<ServerMsg>,
    reader: JoinHandle<()>,
    writer: JoinHandle<()>,
}

pub struct ServerHandle {
    pub port: u16,
    cmd: mpsc::UnboundedSender<Command>,
    pub events: std_mpsc::Receiver<HostEvent>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl ServerHandle {
    pub fn start(port: u16, max: usize, host: &str) -> Result<Self, String> {
        let listener = std::net::TcpListener::bind(("0.0.0.0", port))
            .map_err(|e| format!("Не удалось открыть порт {port}: {e}"))?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        let (cmd, cmd_rx) = mpsc::unbounded_channel();
        let (ev_tx, events) = std_mpsc::channel();
        let lobby = Lobby::new(max, clean_name(host));
        let thread = std::thread::spawn(move || {
            rt.block_on(async {
                match TcpListener::from_std(listener) {
                    Ok(l) => run(l, lobby, cmd_rx, ev_tx).await,
                    Err(e) => eprintln!("сервер: {e}"),
                }
            })
        });
        Ok(ServerHandle {
            port,
            cmd,
            events,
            thread: Some(thread),
        })
    }
    pub fn send(&self, c: Command) {
        // Ошибка означает, что сетевой поток уже завершён.
        let _ = self.cmd.send(c);
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        self.send(Command::Stop);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

async fn reader(id: u64, mut r: tokio::net::tcp::OwnedReadHalf, tx: mpsc::Sender<ConnEvent>) {
    while let Ok(Ok(msg)) = timeout(READ_TIMEOUT, read_msg(&mut r, MAX_FROM_CLIENT)).await {
        if tx.send(ConnEvent::Msg(id, msg)).await.is_err() {
            return;
        }
    }
    let _ = tx.send(ConnEvent::Gone(id)).await;
}

fn open(id: u64, stream: TcpStream, events: mpsc::Sender<ConnEvent>) -> Conn {
    let _ = stream.set_nodelay(true);
    let (r, mut w) = stream.into_split();
    let (tx, mut rx) = mpsc::channel::<ServerMsg>(128);
    let writer = tokio::spawn(async move {
        while let Some(m) = rx.recv().await {
            if !matches!(
                timeout(WRITE_TIMEOUT, write_msg(&mut w, &m)).await,
                Ok(Ok(()))
            ) {
                break;
            }
        }
    });
    Conn {
        seat: None,
        tx,
        reader: tokio::spawn(reader(id, r, events)),
        writer,
    }
}

async fn run(
    listener: TcpListener,
    mut lobby: Lobby,
    mut cmds: mpsc::UnboundedReceiver<Command>,
    host: std_mpsc::Sender<HostEvent>,
) {
    let (conn_tx, mut conn_rx) = mpsc::channel(128);
    let mut conns: HashMap<u64, Conn> = HashMap::new();
    let mut next_id = 0u64;
    let _ = host.send(HostEvent::Lobby(lobby.names.clone()));
    loop {
        tokio::select! {
            accepted = listener.accept() => match accepted {
                Ok((stream, _)) if conns.len() < MAX_CONNECTIONS => {
                    next_id += 1;
                    conns.insert(next_id, open(next_id, stream, conn_tx.clone()));
                }
                Ok(_) => {}
                Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
            },
            Some(event) = conn_rx.recv() => handle(event, &mut lobby, &mut conns, &host),
            cmd = cmds.recv() => match cmd {
                Some(Command::State(s)) => {
                    for c in conns.values().filter(|c| c.seat.is_some()) {
                        // Очередь полна: клиент отстаёт, кадр можно пропустить.
                        let _ = c.tx.try_send(ServerMsg::State((*s).clone()));
                    }
                }
                Some(Command::Start) if lobby.count() >= 2 => start(&mut lobby, &mut conns, &host),
                Some(Command::Start) => {}
                Some(Command::Stop) | None => break,
            },
        }
    }
    drop(listener);
    for (_, c) in conns {
        let _ = c.tx.try_send(ServerMsg::Closed);
        drop(c.tx);
        let _ = timeout(Duration::from_millis(500), c.writer).await;
        c.reader.abort();
    }
}

/// Уплотняет места (без дыр) и рассылает каждому команду начала матча.
fn start(lobby: &mut Lobby, conns: &mut HashMap<u64, Conn>, host: &std_mpsc::Sender<HostEvent>) {
    let old: Vec<usize> = (0..lobby.max)
        .filter(|&i| lobby.names[i].is_some())
        .collect();
    let mut names = vec![None; lobby.max];
    for (new, &o) in old.iter().enumerate() {
        names[new] = lobby.names[o].clone();
    }
    lobby.names = names.clone();
    lobby.started = true;
    for c in conns.values_mut() {
        if let Some(new) = c.seat.and_then(|s| old.iter().position(|&o| o == s)) {
            c.seat = Some(new);
            let _ = c.tx.try_send(ServerMsg::Start {
                seat: new as u8,
                names: names.clone(),
            });
        }
    }
    let _ = host.send(HostEvent::Started(names));
}

fn broadcast_lobby(lobby: &Lobby, conns: &HashMap<u64, Conn>, host: &std_mpsc::Sender<HostEvent>) {
    for c in conns.values().filter(|c| c.seat.is_some()) {
        let _ = c.tx.try_send(ServerMsg::Lobby {
            names: lobby.names.clone(),
        });
    }
    let _ = host.send(HostEvent::Lobby(lobby.names.clone()));
}

fn drop_conn(
    id: u64,
    lobby: &mut Lobby,
    conns: &mut HashMap<u64, Conn>,
    host: &std_mpsc::Sender<HostEvent>,
) {
    let Some(c) = conns.remove(&id) else { return };
    c.reader.abort();
    if let Some(seat) = c.seat {
        lobby.leave(seat);
        let _ = host.send(HostEvent::Left(seat));
        broadcast_lobby(lobby, conns, host);
    }
}

fn handle(
    event: ConnEvent,
    lobby: &mut Lobby,
    conns: &mut HashMap<u64, Conn>,
    host: &std_mpsc::Sender<HostEvent>,
) {
    let (id, msg) = match event {
        ConnEvent::Gone(id) => return drop_conn(id, lobby, conns, host),
        ConnEvent::Msg(id, msg) => (id, msg),
    };
    let Some(c) = conns.get_mut(&id) else { return };
    match (c.seat, msg) {
        (None, ClientMsg::Hello { version, name }) => {
            let joined = if version == VERSION {
                lobby.join(clean_name(&name))
            } else {
                Err(Reject::Version)
            };
            match joined {
                Ok(seat) => {
                    c.seat = Some(seat);
                    let _ = c.tx.try_send(ServerMsg::Welcome {
                        seat: seat as u8,
                        max: lobby.max as u8,
                    });
                    broadcast_lobby(lobby, conns, host);
                }
                Err(r) => {
                    let _ = c.tx.try_send(ServerMsg::Reject(r));
                    // Писатель отправит отказ и закроет соединение, когда канал освободится.
                    if let Some(c) = conns.remove(&id) {
                        c.reader.abort();
                    }
                }
            }
        }
        (Some(seat), ClientMsg::Input { held }) => {
            let _ = host.send(HostEvent::Input { seat, held });
        }
        (_, ClientMsg::Ping) => {
            let _ = c.tx.try_send(ServerMsg::Pong);
        }
        // Leave, повторный Hello или ввод без рукопожатия: отключаем.
        _ => drop_conn(id, lobby, conns, host),
    }
}
