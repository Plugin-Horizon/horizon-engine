use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A player's connection sent `data` on the plugin channel `channel`, which a mod registered
    /// (`register_plugin_channel`). `player` is the sender's UUID. Server-side.
    pub(in crate::game) fn native_plugin_message(
        &mut self,
        player: u128,
        player_entity_id: i32,
        name: &str,
        channel: &str,
        data: &[u8],
    ) {
        self.fire_plugin_message(player, player_entity_id, name, channel, data);
    }
}
