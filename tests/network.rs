use caramelt_n_taffy::game::{World, STEP};
use caramelt_n_taffy::network::client::{parse_address, ClientEvent, ClientHandle};
use caramelt_n_taffy::network::protocol::ServerMsg;
use caramelt_n_taffy::network::server::{Command, HostEvent, ServerHandle};
use std::io::{Read, Write};
use std::time::Duration;

const T: Duration = Duration::from_secs(8);

fn wait_msg(c: &ClientHandle, want: impl Fn(&ServerMsg) -> bool) -> ServerMsg {
    loop {
        match c.events.recv_timeout(T).expect("нет ответа сервера") {
            ClientEvent::Msg(m) if want(&m) => return m,
            ClientEvent::Msg(_) => {}
            ClientEvent::Failed(e) => panic!("{e}"),
        }
    }
}
fn wait_fail(c: &ClientHandle) -> String {
    loop {
        if let ClientEvent::Failed(e) = c.events.recv_timeout(T).expect("нет ошибки") {
            return e;
        }
    }
}
fn wait_host(s: &ServerHandle, want: impl Fn(&HostEvent) -> bool) -> HostEvent {
    loop {
        let e = s.events.recv_timeout(T).expect("нет события хоста");
        if want(&e) {
            return e;
        }
    }
}
fn join(s: &ServerHandle, name: &str) -> ClientHandle {
    let c = ClientHandle::connect(&format!("127.0.0.1:{}", s.port), name).unwrap();
    wait_msg(&c, |m| matches!(m, ServerMsg::Welcome { .. }));
    c
}
fn count(e: &HostEvent) -> usize {
    match e {
        HostEvent::Lobby(n) => n.iter().flatten().count(),
        _ => 0,
    }
}

#[test]
fn full_room_leave_start_input_state_cancel() {
    let s = ServerHandle::start(0, 3, "host").unwrap();
    let a = join(&s, "a");
    let b = join(&s, "b");
    let extra = ClientHandle::connect(&format!("127.0.0.1:{}", s.port), "x").unwrap();
    assert_eq!(wait_fail(&extra), "Комната заполнена");
    drop(a); // место освобождается
    wait_host(&s, |e| count(e) == 2);
    let c = join(&s, "c");
    drop(b);
    wait_host(&s, |e| count(e) == 2);
    s.send(Command::Start);
    // c занимал место 1 или 2, после уплотнения он второй.
    assert!(matches!(
        wait_msg(&c, |m| matches!(m, ServerMsg::Start { .. })),
        ServerMsg::Start { seat: 1, .. }
    ));
    let late = ClientHandle::connect(&format!("127.0.0.1:{}", s.port), "late").unwrap();
    assert_eq!(wait_fail(&late), "Комната уже началась");
    c.input(true);
    wait_host(&s, |e| {
        matches!(
            e,
            HostEvent::Input {
                seat: 1,
                held: true
            }
        )
    });
    let mut w = World::new(&[0, 1], 7);
    w.step(STEP, &mut Vec::new());
    s.send(Command::State(Box::new(w.snapshot(vec![]))));
    wait_msg(&c, |m| matches!(m, ServerMsg::State(_)));
    drop(s);
    assert_eq!(wait_fail(&c), "Хост закрыл комнату");
}

#[test]
fn bad_data_is_rejected_and_server_survives() {
    let s = ServerHandle::start(0, 2, "host").unwrap();
    for payload in [&u32::MAX.to_be_bytes()[..], &[0, 0, 0, 3, b'a', b'b', b'c']] {
        let mut raw = std::net::TcpStream::connect(("127.0.0.1", s.port)).unwrap();
        raw.set_read_timeout(Some(T)).unwrap();
        raw.write_all(payload).unwrap();
        assert!(matches!(raw.read(&mut [0; 16]), Ok(0) | Err(_)));
    }
    let _ok = join(&s, "ok");
}

#[test]
fn connection_errors() {
    assert!(parse_address("abc").is_err());
    assert!(parse_address("1.2.3.4").is_err());
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let c = ClientHandle::connect(&format!("127.0.0.1:{port}"), "a").unwrap();
    assert!(wait_fail(&c).starts_with("Сервер недоступен"));
}
