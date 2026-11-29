//! The `block_physics_cancel` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// On an authoritative server, a block physics process is about to act on the block at `pos`
    /// in state `block` (Paper `BlockPhysicsEvent#setCancelled`). `source` says which process:
    /// `falling` (a gravity block with nothing below it starts to fall, `FallingBlock.tick`),
    /// `neighbor` (the block lost its support to a neighbour's change and would turn to air: a
    /// vine with nothing to hold, a torch without its wall; `block` is its state before) or
    /// `portal_ignite` (fire was lit in an empty Nether portal frame and the portal would fill
    /// it, asked after `portal_spawn`; `pos` is the fire). Set `canceled` to leave the block as
    /// it is: it does not fall, is not removed and the portal does not form. A refused falling
    /// block is not asked again until its next scheduled tick. Other neighbour updates have no
    /// call site here. Falling blocks and support losses are asked on every update that reaches
    /// them: answer fast.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "canceled",
        target = "horizon_client::game::native_hooks::block_physics_cancel::GameLevel<'_>::native_block_physics_cancel",
        cancellable = true,
        neoforge = "none (NeoForge has no such event)",
        paper = "BlockPhysicsEvent"
    )]
    fn block_physics_cancel();
}
