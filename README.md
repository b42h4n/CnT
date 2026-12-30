<h1 align="center"><img alt="CnT" src="assets/logo.png" width="500"></h1>
<p align="center">A Rust arcade game for 2–4 players</p>

https://github.com/user-attachments/assets/1ef4b9d2-591c-4cab-ba29-f83e06989567

[(Читать на русском)](README_RU.md) An arcade game for 2–4 players: each has their own goal and a paddle on a rail. **Hold the button** and the paddle moves forward; release it and it returns. Miss the ball and you lose a life (3 in total). When a player is eliminated, their goal becomes a wall. The last one standing wins.

## Running

You need Rust (stable, via https://rustup.rs) and some system libraries:

    # Debian / Ubuntu
    sudo apt install build-essential pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev
    # Fedora
    sudo dnf install gcc pkgconf libX11-devel libXi-devel mesa-libGL-devel alsa-lib-devel
    # Arch
    sudo pacman -S base-devel libx11 libxi mesa alsa-lib

    cargo run --release

Controls: Space (can be changed in the settings) or the left mouse button; ESC to pause. In network games, pausing does not stop the match.

Settings are stored in `~/.config/CnT/settings.json`.

## Playing over a local network

1. Host: "Play" → "P2P" → "Create room", then choose 2–4 players and a port (7777 by default).
2. Send your friends the address shown on the waiting screen, for example `192.168.1.100:7777`.
3. Guests: "P2P" → "Join", then enter the address.
4. The host clicks "Start game" (at least two players are required).

If you can't connect, open the port in the host's firewall: `sudo ufw allow 7777/tcp` or `sudo firewall-cmd --add-port=7777/tcp`. Make sure client isolation is not enabled on a guest Wi-Fi network. If the host uses a VPN or is connected to several networks, the displayed IP may be the wrong one: check it with `ip -4 addr`.

## Playing over the internet

1. In the host's router, forward external TCP port 7777 to port 7777 on the computer's local IP.
2. Find your public IP (on the router's status page or with `curl ifconfig.me`).
3. Guests enter `PUBLIC_IP:7777`.

**Limitations.** Port forwarding won't help behind CGNAT (common with mobile and some home ISPs: the router's WAN address differs from your public one). In that case you need a public IP from your ISP or a VPN between players (Tailscale, ZeroTier, WireGuard), and you enter the VPN address. The game has no NAT traversal or relay server.

Traffic is not encrypted and rooms have no password, so don't keep the port open unless you need to.

## How networking works

The host simulates the match (at 120 Hz) and sends the state 60 times per second; clients only send "button pressed/released". Frames consist of a length followed by JSON, with at most 512 bytes from a client. More than 6 seconds of silence counts as a disconnect. A player who leaves a match is eliminated.

## Project structure

- `game.rs`, `physics.rs`, `arena.rs`, `obstacles.rs`, `player.rs`, `ai.rs`: game rules, with no graphics or networking
- `network/`: protocol, room, server, client, synchronization
- `session.rs`: a match (offline, host, or client)
- `menu.rs`, `ui.rs`, `render.rs`, `audio.rs`, `main.rs`, `settings.rs`

Tests: `cargo test --release`. The "Online" tab currently shows "Coming soon".

The built-in font is DejaVu Sans Bold (under the free DejaVu license).