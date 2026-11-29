use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A permission provider published other groups for player `player`: `old` before, `new`
    /// now. `player_entity_id` is the player's server entity id when they are online. Side: server.
    pub(in crate::game) fn native_permission_groups_changed(
        &mut self,
        player: u128,
        player_entity_id: Option<i32>,
        old: &mod_api::PermissionGroups,
        new: &mod_api::PermissionGroups,
    ) {
        self.fire_permission_groups_changed(player, player_entity_id, old, new);
    }
}
