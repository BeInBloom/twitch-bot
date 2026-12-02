pub mod command;
pub mod dispatch;
pub mod handlers;
#[allow(dead_code, reason = "access middleware is wired per command on demand")]
pub mod middleware;
pub mod ports;
