use super::*;

impl Game<'_> {
    /// A sweep attack is about to hurt `entity` beside the one the blow hit. Server-side.
    pub(in crate::game) fn native_sweep_attack_victim(
        &mut self,
        call: mod_api::__private::SweepAttackVictimCall<'_>,
    ) {
        self.fire_sweep_attack_victim(call);
    }
}
