use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// Server player `player` (their UUID) has a movement report held for `player_move`: its last
    /// reported location is in level `from_dimension`, the player is in `to_dimension`. Heard right
    /// before `native_player_move`. The guest's state is swapped in. Server-side.
    pub(in crate::game) fn native_player_move_detail(
        &mut self,
        call: mod_api::__private::PlayerMoveDetailCall<'_>,
    ) {
        self.fire_player_move_detail(call);
    }
}
