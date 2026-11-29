use super::*;

impl Game<'_> {
    /// A mod asked whether `player` may `action` the block at `pos` in `dimension`. Set `deny`
    /// to refuse. Server-side.
    pub(in crate::game) fn native_player_build_check(
        &mut self,
        player: u128,
        dimension: &str,
        pos: [i32; 3],
        action: &str,
        deny: &mut bool,
    ) {
        self.fire_player_build_check(player, dimension, pos, action, deny);
    }

    /// `Commands::player_can_build_at`: `None` while no mod listens to `player_build_check`.
    pub(in crate::game) fn native_player_can_build_at(
        &mut self,
        player: u128,
        dimension: &str,
        pos: [i32; 3],
        action: &str,
    ) -> Option<bool> {
        if !mod_api::__private::listened(mod_api::HookId::PlayerBuildCheck) {
            return None;
        }
        let mut deny = false;
        self.native_player_build_check(player, dimension, pos, action, &mut deny);
        Some(!deny)
    }
}
