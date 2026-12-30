use super::protocol::Reject;

#[derive(Debug)]
pub struct Lobby {
    pub max: usize,
    pub names: Vec<Option<String>>,
    pub started: bool,
}

impl Lobby {
    pub fn new(max: usize, host: String) -> Self {
        let max = max.clamp(2, 4);
        let mut names = vec![None; max];
        names[0] = Some(host);
        Lobby {
            max,
            names,
            started: false,
        }
    }
    pub fn join(&mut self, name: String) -> Result<usize, Reject> {
        if self.started {
            return Err(Reject::Started);
        }
        let seat = self
            .names
            .iter()
            .position(Option::is_none)
            .ok_or(Reject::Full)?;
        self.names[seat] = Some(name);
        Ok(seat)
    }
    pub fn leave(&mut self, seat: usize) {
        if seat > 0 && seat < self.max {
            self.names[seat] = None;
        }
    }
    pub fn count(&self) -> usize {
        self.names.iter().flatten().count()
    }
}
