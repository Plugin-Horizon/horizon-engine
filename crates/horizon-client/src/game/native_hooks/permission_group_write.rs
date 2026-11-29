use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A mod asked to put player `uuid` in the group `group` (`add`) or take them out of it. Only
    /// the mod `provider`, which provided `handler`, is called; every other mod is skipped before
    /// the call. Its `true` answers that the change was applied. Side: server.
    pub(in crate::game) fn native_permission_group_write(
        &mut self,
        call: mod_api::__private::PermissionGroupWriteCall<'_>,
    ) {
        self.fire_permission_group_write(call);
    }
}
