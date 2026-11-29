//! The `player_build_check` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A mod asked, with `Commands::player_can_build_at`, whether the player with UUID `player`
    /// may `action` (`break`, `place` or `interact`) the block at `pos` in `dimension`. A mod that
    /// guards land (a region or claim mod) listens and sets `deny` to refuse; leaving it alone
    /// means no objection. Every mod is asked, so one refusal is enough. Not fired by the game's
    /// own block breaking and placing: it is the question other mods put to the protection mods,
    /// which keeps a world editor inside the same rules as the player's hands. A separate
    /// service-style hook rather than `mod_service_call`, which names one provider: the answer
    /// here is the sum of every protection mod's. Server-side.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "deny",
        cancellable = true,
        neoforge = "none (NeoForge has no such query; mods ask by firing BreakEvent and EntityPlaceEvent)",
        paper = "none (Paper plugins ask a protection plugin's own API)"
    )]
    fn player_build_check();
}
