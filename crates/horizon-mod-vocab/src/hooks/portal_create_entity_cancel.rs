//! The `portal_create_entity_cancel` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0530

pub trait Hooks {
    /// The ender dragon `entity` (its network id) was killed in `dimension` and the fight is about
    /// to make the exit portal of the End (`EnderDragonFight.setDragonKilled`; Paper's
    /// `PortalCreateEvent` names the dragon as its entity). `pos` is the portal's origin, the
    /// position the podium is built around. It is asked
    /// before any block is placed. Set `cancel` and the exit portal is not placed; the fight
    /// state is otherwise unchanged and the dragon egg and gateway still follow. A separate hook,
    /// because `portal_create_cancel` names no entity and keeps its signature. Server-side.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        cancellable = true,
        neoforge = "none (NeoForge has no such event)",
        paper = "PortalCreateEvent"
    )]
    fn portal_create_entity_cancel();
}
