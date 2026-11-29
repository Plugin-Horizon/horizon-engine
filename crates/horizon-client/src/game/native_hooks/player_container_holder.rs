use super::*;

impl Game<'_> {
    /// A player opened or closed a window an entity holds. Server-side.
    pub(in crate::game) fn native_player_container_holder(
        &mut self,
        call: mod_api::__private::PlayerContainerHolderCall<'_>,
    ) {
        self.fire_player_container_holder(call);
    }
}
