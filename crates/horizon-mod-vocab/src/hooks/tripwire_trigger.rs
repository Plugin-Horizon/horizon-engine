//! The `tripwire_trigger` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0621

pub trait Hooks {
    /// A tripwire at `pos` of the level `dimension` is about to be tripped (`TripWireBlock.checkPressed`:
    /// it was released and `entities`, their ids, are inside it; the players, mobs and other
    /// entities of the level are listed, a fishing hook or lightning has no id and is left out).
    /// Set `cancel` and the wire stays as it was: not powered, its hooks and neighbours not
    /// updated. It is asked again while the entities stay. Server-side, on authoritative levels
    /// only.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        cancellable = true,
        neoforge = "none (vanilla TripWireBlock.checkPressed; NeoForge adds no event for it)",
        paper = "PlayerInteractEvent (Action.PHYSICAL)",
        target = "horizon_client::game::native_hooks::base::GameLevel<'_>::native_tripwire_trigger"
    )]
    fn tripwire_trigger();
}
