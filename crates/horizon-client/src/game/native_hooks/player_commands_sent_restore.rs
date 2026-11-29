use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// The server is about to send player `player` (called `name`) their command tree, which
    /// leaves out the root commands in `hidden` for their level; the listeners push the ones to put
    /// back to `restore`. Asked right after `native_player_commands_sent`, in the same state
    /// (swapped in for a player who is on, not for one who is joining). Server-side.
    pub(in crate::game) fn native_player_commands_sent_restore(
        &mut self,
        call: mod_api::__private::PlayerCommandsSentRestoreCall<'_>,
    ) {
        self.fire_player_commands_sent_restore(call);
    }
}
