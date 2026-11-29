use super::*;

impl HitLevel<'_> {
    /// `LivingEntity.hurtServer` is about to hurt `entity` of type `kind` by `source`;
    /// `victim_tamed` and `victim_owner` are a tamable mob's tame flag and owner's UUID (`None`
    /// for another entity). Set `cancel` to drop the hit. The level is the hit's.
    pub(in crate::game) fn native_living_incoming_damage_detail(
        &mut self,
        entity: i32,
        kind: &str,
        source: &HurtSource<'_>,
        victim_tamed: Option<bool>,
        victim_owner: Option<u128>,
        cancel: &mut bool,
    ) {
        self.fire_living_incoming_damage_detail(
            entity,
            kind,
            source,
            victim_tamed,
            victim_owner,
            cancel,
        );
    }
}
