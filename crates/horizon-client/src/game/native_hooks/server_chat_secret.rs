use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// Player `player` (entity `player_id`, called `username`) typed `raw_text`, which
    /// `native_server_chat` let through; the listeners set `secret` when the line must not reach the
    /// log or the event stream. Heard after `native_server_chat`, before the message is broadcast.
    /// Server-side.
    pub(in crate::game) fn native_server_chat_secret(
        &mut self,
        call: mod_api::__private::ServerChatSecretCall<'_>,
    ) {
        self.fire_server_chat_secret(call);
    }
}
