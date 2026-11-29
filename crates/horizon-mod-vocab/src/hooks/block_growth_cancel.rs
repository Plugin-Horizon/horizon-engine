//! The `block_growth_cancel` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// On an authoritative server, `kind` (`grass`, `mycelium` or `dripstone`) spreads from the
    /// block at `from` onto the block at `to` in `dimension`, which would become `after`
    /// (`SpreadingSnowyBlock.randomTick`, or `SpeleothemBlock.randomTick` for a pointed dripstone
    /// growing its tip onto `to`; Paper `BlockSpreadEvent#setCancelled` with the new state). Set `canceled` to leave `to` as it is. Asked on every random tick of a spreading
    /// block that found a target: answer fast. Vine and sculk spread are `natural_block_spread`,
    /// rock formation (cobblestone, stone, basalt) is `fluid_place_block`.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "canceled",
        target = "horizon_client::game::native_hooks::block_growth_cancel::GameLevel<'_>::native_block_growth_cancel",
        cancellable = true,
        neoforge = "none (NeoForge has no such event)",
        paper = "BlockSpreadEvent"
    )]
    fn block_growth_cancel();
}
