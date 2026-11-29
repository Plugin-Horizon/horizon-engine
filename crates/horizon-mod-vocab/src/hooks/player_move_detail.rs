//! The `player_move_detail` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0511

pub trait Hooks {
    /// The levels of a movement report `player_move` is about to hear, heard right before it, once
    /// for each report `player_move` hears: `from_dimension` is the level the player's last
    /// reported location (`player_move`'s `from`) is in, `to_dimension` the level they are in now
    /// (`PlayerMoveEvent#getFrom().getWorld()` against `getTo().getWorld()`). The last reported
    /// location follows every join, teleport and level change, so the two are the same level for
    /// every report the engine holds today; a mod that keeps its own samples across a level change
    /// compares them to stay correct if that ever changes. Dimension keys such as
    /// `minecraft:overworld`. A mod listening to this hook alone is told too: the report is held
    /// for the mods the same way. The player's state is swapped in. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (NeoForge has no player move event)",
        paper = "PlayerMoveEvent",
        cancellable = false
    )]
    fn player_move_detail(player: u128, from_dimension: &str, to_dimension: &str);
}
