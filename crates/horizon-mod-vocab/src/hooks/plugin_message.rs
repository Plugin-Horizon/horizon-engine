//! The `plugin_message` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0640

pub trait Hooks {
    /// A player's connection sent a plugin message on a channel a mod registered with
    /// `register_plugin_channel` (Bukkit's `PluginMessageListener.onPluginMessageReceived`):
    /// `player` is the sender's UUID, `channel` the channel and `data` the message's bytes, as
    /// they were sent. A proxy such as Velocity or BungeeCord is the usual sender: a network
    /// plugin on the proxy answers a backend's `BungeeCord` request, or a tab-list bridge
    /// (`tab:bridge-6`) sends its player list. No client declared the channel, so no
    /// registered-payload negotiation is involved. Every mod hears the message; the sender is
    /// not swapped in (`host.players().acting_player()` is not set). Only registered channels are
    /// heard: a message on any other channel is dropped, as before. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (NeoForge has no unnegotiated plugin channels; a mod registers a payload with its peer)"
    )]
    fn plugin_message();
}
