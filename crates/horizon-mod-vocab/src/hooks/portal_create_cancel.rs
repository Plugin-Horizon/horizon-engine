//! The `portal_create_cancel` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A Nether portal is about to be built for a dimension travel, or an End platform is about to
    /// be made for an arrival (Paper's `PortalCreateEvent#setCancelled`). `dimension` is the
    /// dimension the blocks go into. `pos` is the approximate exit position the portal is searched
    /// near for a Nether portal, and the platform origin for an End platform. It is asked before any
    /// block is placed. Set `cancel` and nothing is built: a travel that needed the portal finds
    /// no exit and does not happen, and an End arrival stands on whatever is there. A separate hook,
    /// because `portal_create` only listens, after the blocks are in the world, and keeps its
    /// published signature. Server-side.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        cancellable = true,
        neoforge = "none (NeoForge has no such event)"
    )]
    fn portal_create_cancel();
}
