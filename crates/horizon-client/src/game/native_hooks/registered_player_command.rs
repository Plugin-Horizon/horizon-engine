use super::*;

impl Game<'_> {
    pub(in crate::game) fn native_registered_player_command(
        &mut self,
        player: PlayerRef,
        permission: u8,
        raw: &str,
        ran: &mut bool,
    ) {
        // The mods see the bots while they run a command.
        let _scope = crate::game::native_server::ModsCommandScope::enter();
        self.fire_registered_player_command(player, permission, raw, ran);
    }
}
