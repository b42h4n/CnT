//! Сеть: хост-авторитарный TCP. Tokio работает в отдельном потоке, игра общается с ним каналами.
pub mod client;
pub mod lobby;
pub mod protocol;
pub mod server;
pub mod sync;

/// Локальный IP в сети. UDP connect не отправляет пакетов, а только выбирает интерфейс.
pub fn local_ip() -> Option<std::net::IpAddr> {
    for probe in ["192.168.255.254:9", "10.255.255.254:9", "8.8.8.8:80"] {
        let ip = std::net::UdpSocket::bind("0.0.0.0:0")
            .and_then(|s| s.connect(probe).and_then(|_| s.local_addr()))
            .map(|a| a.ip());
        if let Ok(ip) = ip {
            if !ip.is_loopback() && !ip.is_unspecified() {
                return Some(ip);
            }
        }
    }
    None
}
