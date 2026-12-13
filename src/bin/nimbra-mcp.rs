//! `nimbra-mcp`: how an assistant (Claude, Cursor, VS Code…) reaches Nimbra. The assistant
//! starts it and speaks MCP on its stdin and stdout; it passes every byte to the running
//! Nimbra and back, and holds no mail, no sign-in and no MCP logic of its own (the app
//! serves the tools, so a newer spec never needs a newer helper). When Nimbra isn't
//! running it starts it, in the background. Its own messages go to stderr only: stdout
//! carries the protocol.

#[path = "../mcp/place.rs"]
mod place;
#[path = "../mcp/relay.rs"]
mod relay;

fn main() -> std::process::ExitCode {
    relay::run()
}
