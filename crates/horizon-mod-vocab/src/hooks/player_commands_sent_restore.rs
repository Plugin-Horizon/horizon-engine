//! The `player_commands_sent_restore` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0512

pub trait Hooks {
    /// The other half of `player_commands_sent`: the root commands a player's level keeps out
    /// of the tree the server sends them (a vanilla command that needs a higher level), which a
    /// mod may put back. Asked at the same moments as `player_commands_sent`, right after it.
    /// `hidden` lists those roots (the tree of the highest level less the player's, the mods'
    /// own roots and what `player_commands_sent` took out not among them); push a name from it to
    /// `restore` and that client gets the command, with everything it leads to, so it completes
    /// and highlights it. A name that is not in `hidden` is ignored. Like `player_commands_sent`
    /// it changes only what the client is shown: the server still checks the player's level when
    /// they run it, which a permissions mod answers in `player_command`. The answer is kept like
    /// `player_commands_sent`'s and the hub sends it again with every tree. For a player who is
    /// already on, their state is swapped in; for one who is joining it is not. Server-side.
    #[hook(
        side = "server",
        contract = "collect",
        out = "restore",
        neoforge = "none (NeoForge 26.3 has no such event)",
        paper = "PlayerCommandSendEvent (Paper cannot add commands either)"
    )]
    fn player_commands_sent_restore(
        player: u128,
        name: &str,
        hidden: &[String],
        restore: &mut Vec<String>,
    );
}
