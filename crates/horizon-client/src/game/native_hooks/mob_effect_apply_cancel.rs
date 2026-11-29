use super::*;

impl Game<'_> {
    /// The living entity `entity` is about to get `effect` at `amplifier` from `source`
    /// (`conduit`, `beacon`, `potion` or `other`). Set `cancel` to refuse it. Server-side.
    pub(in crate::game) fn native_mob_effect_apply_cancel(
        &mut self,
        entity: i32,
        effect: &str,
        amplifier: i32,
        source: &str,
        cancel: &mut bool,
    ) {
        self.fire_mob_effect_apply_cancel(entity, effect, amplifier, source, cancel);
    }
}
