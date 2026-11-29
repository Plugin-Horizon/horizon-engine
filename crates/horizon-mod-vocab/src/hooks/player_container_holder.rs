//! The `player_container_holder` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The menu `player` (`name`) opens or closes is held by an entity, not a block: a chest or
    /// hopper minecart's window, or the inventory of a chested donkey, mule or llama. `entity` is
    /// that entity's id, `menu` the menu type `player_container_open` told (a mount's inventory is
    /// `horizon:mount_inventory`), `dimension` the level it is in, and `opened` is true when the
    /// window opens and false when it closes. Heard right after `player_container_open`, and
    /// after `player_container_close` for the close (the entity's items are where the window left
    /// them), once for each, so a mod reads the entity's slots (`ENTITY_ITEMS`) on both and tells
    /// what was taken and put, as it does for a block's inventory by position. The player's state
    /// is swapped in, as for the two hooks it follows. Listen-only; a separate hook, because
    /// `player_container_open` and `player_container_close` keep their published signatures and
    /// name a block position only. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (PlayerContainerEvent has no holder; a vehicle's menu is reached through its entity)",
        paper = "InventoryOpenEvent"
    )]
    fn player_container_holder(
        player: u128,
        name: &str,
        dimension: &str,
        menu: &str,
        entity: u32,
        opened: bool,
    );
}
