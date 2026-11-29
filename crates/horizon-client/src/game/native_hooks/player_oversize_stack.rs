use super::*;

impl Game<'_> {
    /// The stack in a slot of a server player holds more than its item's maximum (`call` names
    /// the player, slot, item, count and maximum). Set `cancel` to remove it. Server-side.
    pub(in crate::game) fn native_player_oversize_stack(
        &mut self,
        call: mod_api::__private::PlayerOversizeStackCall<'_>,
    ) {
        self.fire_player_oversize_stack(call);
    }
}
