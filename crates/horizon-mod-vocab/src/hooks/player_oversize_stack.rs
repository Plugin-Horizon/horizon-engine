//! The `player_oversize_stack` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0611

pub trait Hooks {
    /// A server player's inventory changed (the moment `player_inventory_changed` is told) and
    /// the stack in `slot` holds `count` of `item`, more than the `max` its item stacks to.
    /// `slot` counts as `player_inventory_changed`'s stacks do: 0..36 the main inventory, 36..40
    /// the armour (feet, legs, chest, head), 40 the off hand. Such a stack comes from commands,
    /// data edits or old saves; the game itself never builds one. Set `cancel` and the stack is
    /// removed from the slot, so a server can stop an "infinite stack" the moment it arrives.
    /// Asked once per oversize slot, before `player_inventory_changed`, whenever the inventory changed.
    /// Server-side. Paper has no event for this; WorldGuard
    /// polls inventories for it.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        cancellable = true,
        neoforge = "none (NeoForge has no such event)"
    )]
    fn player_oversize_stack(
        player: u128,
        name: &str,
        slot: i32,
        item: &str,
        count: i32,
        max: i32,
        cancel: &mut bool,
    );
}
