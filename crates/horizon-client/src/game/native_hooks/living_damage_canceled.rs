use super::*;

impl HitLevel<'_> {
    /// A hit a `living_incoming_damage` listener canceled: entity `entity` of type `kind` would
    /// have been hurt by `source`; `container` is the hit as it stood when it was canceled. It
    /// only listens, and fires once per canceled hit, right after the cancel.
    pub(in crate::game) fn native_living_damage_canceled(
        &mut self,
        entity: i32,
        kind: &str,
        source: &HurtSource<'_>,
        container: &mod_api::DamageContainer,
    ) {
        self.fire_living_damage_canceled(entity, kind, source, container);
    }
}
