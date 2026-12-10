#[derive(Debug, Clone, PartialEq, Default)]
pub enum Status {
    #[default]
    Connecting,
    Connected,
    Reconnecting(u8),
    Failed(String),
}
