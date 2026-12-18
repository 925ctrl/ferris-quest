/// A message between game servers.
pub enum Message {
    Ping,
    Move { x: i32, y: i32 },
    Report([u8; 512]), // Your code here: this variant makes every message huge
}

impl Message {
    pub fn report(data: [u8; 512]) -> Message {
        Message::Report(data)
    }

    /// The sum of the report's bytes, or `None` if it is not a report.
    pub fn report_sum(&self) -> Option<u32> {
        match self {
            Message::Report(data) => Some(data.iter().map(|&b| u32::from(b)).sum()),
            _ => None,
        }
    }

    pub fn is_ping(&self) -> bool {
        matches!(self, Message::Ping)
    }
}
