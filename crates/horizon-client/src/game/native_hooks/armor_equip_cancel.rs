use super::*;

impl Game<'_> {
    /// The acting player is about to put `item` into the armour slot `slot` (`head`, `chest`,
    /// `legs` or `feet`). `source` is `hand`: a right click with the armour in hand. Set `cancel`
    /// to leave the slot and the hand as they are. Server-side.
    pub(in crate::game) fn native_armor_equip_cancel(
        &mut self,
        player: u128,
        slot: &str,
        item: &ItemStack,
        source: &str,
        cancel: &mut bool,
    ) {
        self.fire_armor_equip_cancel(player, slot, item, source, cancel);
    }
}
