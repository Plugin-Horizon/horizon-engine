//! The `tnt_primed_detail` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// TNT at `pos` of the level `dimension` was just let through by `tnt_primed` (no mod
    /// cancelled it, and `tnt_explodes` is on): the fuse is about to be lit. `player` is the
    /// server player whose click lit it, or the one who shot the arrow that did (a click's player
    /// has their state swapped in), None when no player is behind it. `cause` is why it primes, as
    /// Bukkit's `TNTPrimeEvent.getCause()` names it: `item` (a flint and steel or fire charge
    /// used on it), `projectile` (an arrow), `dispenser` (a dispenser's flint and steel or TNT
    /// item), `fire` (it burnt), `redstone` (a signal reached it) or `block_break` (unstable TNT
    /// broken). Set `cancel` and the TNT is not primed: the block stays, as when `tnt_primed`
    /// refuses. A separate hook, because `tnt_primed` keeps its published signature and names
    /// neither level nor cause. Server-side and in single player.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        cancellable = true,
        neoforge = "none (NeoForge has no TNT priming event)",
        paper = "TNTPrimeEvent"
    )]
    fn tnt_primed_detail();
}
