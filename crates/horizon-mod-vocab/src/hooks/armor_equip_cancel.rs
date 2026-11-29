//! The `armor_equip_cancel` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The player `player` is about to put `item` into the armour slot `slot` (`head`, `chest`,
    /// `legs` or `feet`), asked before the worn piece, the hand or any statistic changes.
    /// `source` says how: `hand` (a right click with the armour in hand,
    /// `Equippable.swapWithEquipmentSlot`). Set `cancel` and nothing is equipped: the click is
    /// refused as a worn Curse of Binding piece refuses it, and the other hand still gets its
    /// turn. Equipping from the inventory menu and a dispenser are not asked here: a dispenser
    /// is `block_dispense`. A separate hook, because `on_equip` only hears after the change.
    /// Server-side.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        cancellable = true,
        neoforge = "none (NeoForge has no such event)",
        paper = "PlayerArmorChangeEvent (not cancellable; Paper has no cancellable equip event)"
    )]
    fn armor_equip_cancel();
}
