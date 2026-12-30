//! Один матч: офлайн с ботами, хост или клиент.
use caramelt_n_taffy::ai::{Bot, Difficulty};
use caramelt_n_taffy::game::{Event, World, STEP};
use caramelt_n_taffy::network::client::{ClientEvent, ClientHandle};
use caramelt_n_taffy::network::protocol::ServerMsg;
use caramelt_n_taffy::network::server::{Command, HostEvent, ServerHandle};
use caramelt_n_taffy::network::sync;
use caramelt_n_taffy::settings::Language;

pub enum Role {
    Offline {
        bots: Vec<Bot>,
        level: Difficulty,
    },
    Host {
        server: ServerHandle,
        inputs: [bool; 4],
        ip: String,
    },
    Client {
        link: ClientHandle,
        sent: bool,
    },
}

pub struct Session {
    pub role: Role,
    pub world: World,
    pub names: Vec<Option<String>>,
    pub me: usize,
    /// Клиент получил Welcome.
    pub joined: bool,
    pub playing: bool,
    acc: f32,
    send_acc: f32,
    pending: Vec<Event>,
}

fn seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

fn world_for(names: &[Option<String>]) -> World {
    let seats: Vec<usize> = (0..names.len()).filter(|&i| names[i].is_some()).collect();
    World::new(&seats, seed())
}

impl Session {
    fn new(role: Role, names: Vec<Option<String>>) -> Self {
        let world = world_for(&names);
        Session {
            role,
            world,
            names,
            me: 0,
            joined: false,
            playing: false,
            acc: 0.0,
            send_acc: 0.0,
            pending: vec![],
        }
    }

    pub fn offline(nick: &str, count: usize, level: Difficulty) -> Self {
        Self::offline_with_language(nick, count, level, Language::Ru)
    }

    pub fn offline_with_language(
        nick: &str,
        count: usize,
        level: Difficulty,
        language: Language,
    ) -> Self {
        let mut names = vec![Some(nick.to_string())];
        let bot_name = if matches!(language, Language::En) {
            "Bot"
        } else {
            "Бот"
        };
        names.extend((1..=count).map(|i| Some(format!("{bot_name} {i}"))));
        let bots = (1..=count)
            .map(|i| Bot::new(i, level, seed() + i as u64 * 7919))
            .collect();
        let mut s = Self::new(Role::Offline { bots, level }, names);
        s.playing = true;
        s
    }

    pub fn host(server: ServerHandle, max: usize, nick: &str, ip: String) -> Self {
        let mut names = vec![None; max];
        names[0] = Some(nick.to_string());
        Self::new(
            Role::Host {
                server,
                inputs: [false; 4],
                ip,
            },
            names,
        )
    }

    pub fn client(link: ClientHandle) -> Self {
        Self::new(Role::Client { link, sent: false }, vec![])
    }

    pub fn count(&self) -> usize {
        self.names.iter().flatten().count()
    }

    pub fn can_restart(&self) -> bool {
        match self.role {
            Role::Offline { .. } => true,
            Role::Host { .. } => self.count() >= 2,
            Role::Client { .. } => false,
        }
    }

    /// Для хоста это также команда начала матча.
    pub fn restart(&mut self) {
        match &mut self.role {
            Role::Offline { bots, level } => {
                for b in bots.iter_mut() {
                    *b = Bot::new(b.seat, *level, seed() + b.seat as u64 * 7919);
                }
                self.world = world_for(&self.names);
                self.acc = 0.0;
            }
            Role::Host { server, .. } => server.send(Command::Start),
            Role::Client { .. } => {}
        }
    }

    /// Возвращает события матча; Err — соединение с комнатой потеряно.
    pub fn update(&mut self, dt: f32, held: bool, paused: bool) -> Result<Vec<Event>, String> {
        let dt = dt.min(0.1);
        let mut events = Vec::new();
        match &mut self.role {
            Role::Offline { bots, .. } => {
                if !paused {
                    self.acc += dt;
                    while self.acc >= STEP {
                        self.acc -= STEP;
                        self.world.paddles[0].held = held;
                        for b in bots.iter_mut() {
                            self.world.paddles[b.seat].held = b.update(&self.world, STEP);
                        }
                        self.world.step(STEP, &mut events);
                    }
                }
            }
            Role::Host { server, inputs, .. } => {
                while let Ok(e) = server.events.try_recv() {
                    match e {
                        HostEvent::Lobby(n) => self.names = n,
                        HostEvent::Started(n) => {
                            self.world = world_for(&n);
                            self.names = n;
                            self.playing = true;
                            *inputs = [false; 4];
                            self.pending.clear();
                        }
                        HostEvent::Input { seat, held } => {
                            if let Some(i) = inputs.get_mut(seat) {
                                *i = held;
                            }
                        }
                        HostEvent::Left(seat) => {
                            if self.playing {
                                self.world.eliminate(seat);
                            }
                            if let Some(n) = self.names.get_mut(seat) {
                                *n = None;
                            }
                        }
                    }
                }
                if self.playing {
                    inputs[0] = held;
                    self.acc += dt;
                    while self.acc >= STEP {
                        self.acc -= STEP;
                        for (p, &h) in self.world.paddles.iter_mut().zip(inputs.iter()) {
                            p.held = h;
                        }
                        self.world.step(STEP, &mut events);
                    }
                    self.pending.extend(events.iter().copied());
                    self.send_acc += dt;
                    if self.send_acc >= 1.0 / 60.0 {
                        self.send_acc %= 1.0 / 60.0;
                        let snap = self.world.snapshot(std::mem::take(&mut self.pending));
                        server.send(Command::State(Box::new(snap)));
                    }
                }
            }
            Role::Client { link, sent } => {
                while let Ok(e) = link.events.try_recv() {
                    match e {
                        ClientEvent::Failed(reason) => return Err(reason),
                        ClientEvent::Msg(ServerMsg::Welcome { seat, max }) => {
                            self.me = (seat as usize).min(3);
                            self.names = vec![None; (max as usize).min(4)];
                            self.joined = true;
                        }
                        ClientEvent::Msg(ServerMsg::Lobby { mut names }) => {
                            names.truncate(4);
                            self.names = names;
                        }
                        ClientEvent::Msg(ServerMsg::Start { seat, mut names }) => {
                            names.truncate(4);
                            self.me = (seat as usize).min(3);
                            self.world = world_for(&names);
                            self.names = names;
                            self.playing = true;
                            *sent = false;
                        }
                        ClientEvent::Msg(ServerMsg::State(s)) => {
                            sync::apply_snapshot(&mut self.world, &s, self.me);
                            events.extend(s.events);
                        }
                        ClientEvent::Msg(_) => {}
                    }
                }
                if self.playing {
                    if held != *sent {
                        link.input(held);
                        *sent = held;
                    }
                    sync::extrapolate(&mut self.world, self.me, held, dt);
                }
            }
        }
        Ok(events)
    }
}
