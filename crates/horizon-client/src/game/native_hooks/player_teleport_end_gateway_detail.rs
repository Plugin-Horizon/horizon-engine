use super::*;

impl Game<'_> {
    /// A server player is about to travel through the End gateway at `gateway` and will land at
    /// `landing` (`exact`: the exit as it is; otherwise it is searched around, or not yet found).
    /// A mod may change `landing`; set `cancel` to leave them at the entrance. Server-side.
    pub(in crate::game) fn native_player_teleport_end_gateway_detail(
        &mut self,
        player: u128,
        name: &str,
        gateway: [i32; 3],
        landing: &mut [f64; 3],
        exact: bool,
        cancel: &mut bool,
    ) {
        self.fire_player_teleport_end_gateway_detail(player, name, gateway, landing, exact, cancel);
    }
}
