//! The `permission_groups_changed` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A permission provider published other groups for player `player` with
    /// `permission_set_groups`: `old` are the groups it published before (empty when none) and
    /// `new` the ones it publishes now; an empty `new` means it took them back. Fired once per
    /// change, after the change and inside the provider's call, so a listener that reads
    /// `permission_groups` sees `new`. Not fired for a value equal to the stored one. The
    /// player need not be online: `player_entity_id` is their server entity id when they are.
    /// Side: server.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (no NeoForge counterpart; permission groups are a Horizon service)"
    )]
    fn permission_groups_changed();
}
