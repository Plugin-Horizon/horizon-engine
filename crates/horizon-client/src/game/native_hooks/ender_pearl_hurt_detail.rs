use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A player's pearl is about to teleport its `owner` (`pearl` its projectile id); the listeners
    /// may set `hurt` to false (no fall damage). Heard after the teleport hooks did not cancel.
    /// Server-side.
    pub(in crate::game) fn native_ender_pearl_hurt_detail(
        &mut self,
        call: mod_api::__private::EnderPearlHurtDetailCall,
    ) {
        self.fire_ender_pearl_hurt_detail(call);
    }
}
