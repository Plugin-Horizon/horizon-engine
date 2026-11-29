//! The `server_chat_secret` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0513

pub trait Hooks {
    /// A player's chat message that `server_chat` let through is about to be broadcast: a mod
    /// that knows the line carries a secret (a key, a password typed where a command was meant)
    /// sets `secret`. A secret message is still delivered as it is, and still counts toward the
    /// chat spam limit, but a dedicated server writes it nowhere: no log line and no `chat` event
    /// in the event stream. The engine logs a message only after `server_chat` ran and never
    /// logs a command line a player typed, so cancelling it in `server_chat` or `player_command`
    /// leaves nothing in the log either; this hook is for the message that must go out. `player_id`
    /// is the server's entity id for the player, `player` their UUID, `username` their name and
    /// `raw_text` what they typed. Not heard for a cancelled message. Server-side, with no
    /// player's state swapped in.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (NeoForge has no such event; chat is logged by the server after ServerChatEvent)",
        paper = "AsyncChatEvent (Paper logs the message after the event; plugins cancel it)",
        cancellable = false
    )]
    fn server_chat_secret(
        player_id: i32,
        player: u128,
        username: &str,
        raw_text: &str,
        secret: &mut bool,
    );
}
