//! The `mod_service_call` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Another mod called service `service` of mod `provider` with `host.commands().call_mod_service`.
    /// Only mod `provider` (the namespace of the service name, its `[mod] id`) hears it; every other
    /// mod is skipped. Answer with the reply bytes to handle the call, or leave `reply` empty for a
    /// service name this mod does not provide (the caller then gets `ModServiceError::Unhandled`).
    /// `payload` is the caller's bytes, opaque to the engine; both mods agree on their layout. The
    /// provider runs on the server thread inside the caller's turn, with the same host access.
    #[hook(
        side = "server",
        contract = "replace",
        out = "reply",
        answered_by = "mod",
        owner = "provider",
        neoforge = "none (NeoForge has no mod-to-mod call; mods use each other's classes or IMC)",
        paper = "none (Paper plugins use ServicesManager or another plugin's API classes)"
    )]
    fn mod_service_call();
}
