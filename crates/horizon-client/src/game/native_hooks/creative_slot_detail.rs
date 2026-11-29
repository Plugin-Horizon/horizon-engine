use super::*;

impl Game<'_> {
    /// A creative player sets `slot` to a whole `stack` no mod refused. Server-side.
    pub(in crate::game) fn native_creative_slot_detail(
        &mut self,
        call: mod_api::__private::CreativeSlotDetailCall<'_>,
    ) {
        self.fire_creative_slot_detail(call);
    }
}
