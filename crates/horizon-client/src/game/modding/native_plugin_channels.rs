//! Plugin channels: `register_plugin_channel`, the `plugin_message` hook and
//! `player_send_plugin_message`. The messages are plain custom payloads that no client declared,
//! as a proxy and the plugins behind it exchange them (Bukkit's `Messenger`).
use super::Game;
use horizon_protocol::packets::{
    configuration::CustomPayload, custom_payload, play::Clientbound as C,
};
use mod_api::{Identifier, PlayerRef, PluginChannelError};

/// Plugin channels one server holds at most (Bukkit's `CraftPlayer.addChannel` refuses past 128).
pub(crate) const MAX_PLUGIN_CHANNELS: usize = 128;
/// The payload channel a client or proxy lists its plugin channels on.
const REGISTER: &str = "minecraft:register";

/// The channel's `namespace:path` text, which is how it travels.
fn text(channel: &Identifier) -> String {
    format!("{}:{}", channel.namespace(), channel.path())
}

/// The `minecraft:register` body: the channels, NUL-separated, as Bukkit and Velocity read it.
fn register_body(channels: &[String]) -> Vec<u8> {
    channels.join("\0").into_bytes()
}

impl Game<'_> {
    /// Registers `channel` for this server. Whether it is new; refused for a reserved namespace,
    /// past [`MAX_PLUGIN_CHANNELS`] and off a server. Everyone online is told the channel. Side: server.
    pub(super) fn register_plugin_channel(
        &mut self,
        channel: &Identifier,
    ) -> Result<bool, PluginChannelError> {
        if self.remote.is_some() {
            return Err(PluginChannelError::NotConnected);
        }
        if matches!(channel.namespace(), "minecraft" | "horizon") {
            return Err(PluginChannelError::Reserved);
        }
        let channel = text(channel);
        if self.plugin_channels.contains(&channel) {
            return Ok(false);
        }
        if self.plugin_channels.len() >= MAX_PLUGIN_CHANNELS {
            return Err(PluginChannelError::TooManyChannels);
        }
        self.plugin_channels.push(channel.clone());
        let everyone: Vec<u128> = self
            .lan
            .as_ref()
            .map(|host| host.hub.online_players().map(|g| g.uuid).collect())
            .unwrap_or_default();
        for uuid in everyone {
            self.native_send(uuid, register_packet(&[channel.clone()]));
        }
        Ok(true)
    }

    /// Tells a player who just joined the registered channels, as Paper does after a join, so a
    /// proxy that waits for the list forwards their messages. Nothing when none is registered.
    pub(in crate::game) fn announce_plugin_channels(&mut self, player: u128) {
        if self.plugin_channels.is_empty() {
            return;
        }
        let packet = register_packet(&self.plugin_channels);
        self.native_send(player, packet);
    }

    /// Forgets the registered channels, when the server closes. Side: server.
    pub(in crate::game) fn reset_plugin_channels(&mut self) {
        self.plugin_channels.clear();
    }

    /// Whether `channel` is registered. Side: server.
    pub(in crate::game) fn is_plugin_channel(&self, channel: &str) -> bool {
        self.plugin_channels.iter().any(|c| c == channel)
    }

    /// A guest's connection sent `data` on a registered channel: the mods hear it, with no
    /// player's state swapped in. Side: server.
    pub(in crate::game) fn guest_plugin_message(&mut self, conn: u32, channel: &str, data: &[u8]) {
        let Some((uuid, entity_id, name)) = self
            .lan
            .as_ref()
            .and_then(|host| host.hub.guest(conn))
            .map(|g| (g.uuid, g.entity_id, g.name.clone()))
        else {
            return;
        };
        self.native_plugin_message(uuid, entity_id, &name, channel, data);
    }

    /// Sends `data` on a registered channel to `player`. Side: server.
    pub(super) fn player_send_plugin_message(
        &mut self,
        player: PlayerRef,
        channel: &Identifier,
        data: &[u8],
    ) -> Result<(), PluginChannelError> {
        let channel = text(channel);
        if !self.is_plugin_channel(&channel) {
            return Err(PluginChannelError::NotRegistered);
        }
        if data.len() > custom_payload::CLIENTBOUND_LIMIT {
            return Err(PluginChannelError::TooLarge {
                size: data.len() as u64,
                limit: custom_payload::CLIENTBOUND_LIMIT as u64,
            });
        }
        if self.remote.is_some() {
            return Err(PluginChannelError::NotConnected);
        }
        let reachable = self.native_acting_player() == Some(player)
            || self.online_player_record(player).is_some();
        if !reachable {
            return Err(PluginChannelError::NotConnected);
        }
        let packet = C::CustomPayload(CustomPayload {
            channel,
            data: data.to_vec(),
        });
        if self.native_send(player.uuid(), packet) {
            Ok(())
        } else {
            Err(PluginChannelError::NotConnected)
        }
    }
}

fn register_packet(channels: &[String]) -> C {
    C::CustomPayload(CustomPayload {
        channel: REGISTER.to_owned(),
        data: register_body(channels),
    })
}
