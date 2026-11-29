//! The `creative_slot_detail` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A creative-mode player sets a slot of their inventory from the creative screen, as
    /// `creative_slot` hears it, with the whole `stack` put there: its components, custom name,
    /// enchantments, contents and the rest, where `creative_slot` names only the item and the
    /// count. `slot` is the same inventory menu slot (below 0 is a stack thrown out of the
    /// screen). Heard right after `creative_slot` when no mod cancelled the packet, and only for a
    /// real stack: an emptied slot is told by `creative_slot` alone (`minecraft:air`). Listen-only;
    /// a separate hook, because `creative_slot` keeps its published signature. The
    /// player's state is swapped in, as for `creative_slot`. Server-side, for every player of the
    /// world.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (vanilla ServerGamePacketListenerImpl.handleSetCreativeModeSlot; NeoForge adds no event or extension for it)",
        paper = "InventoryCreativeEvent"
    )]
    fn creative_slot_detail(player: u128, name: &str, slot: i32, stack: &ItemStack);
}
