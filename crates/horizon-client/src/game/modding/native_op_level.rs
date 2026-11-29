//! `player_set_op_level` (`ServerHost`): a mod sets a player's operator level in the dedicated
//! server's operator list, as `/op` and `/deop` do.
use super::Game;
use mod_api::{PermissionLevel, PlayerRef, PlayerWorldRefusal as Refusal};

impl Game<'_> {
    /// Sets the online player's operator level (`All` removes their entry). A client is `Client`,
    /// so is a server with no operator list; a stale handle is `Stale`, a fake player
    /// `NoConnection`. Nothing is written for a refusal. Side: server.
    pub(super) fn player_set_op_level(
        &mut self,
        player: PlayerRef,
        level: PermissionLevel,
    ) -> Result<(), Refusal> {
        self.player_connection(player)?;
        self.set_op_level_of_online_player(player.uuid(), level)
    }
}
