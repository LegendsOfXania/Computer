mod app;
mod ui;

#[derive(Debug, Clone, PartialEq, Default)]
enum Status {
    #[default]
    Connecting,
    Connected,
    Reconnecting(u8),
    Failed(String),
}
