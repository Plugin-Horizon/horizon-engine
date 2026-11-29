//! The `living_incoming_damage_detail` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0612

pub trait Hooks {
    /// `LivingEntity.hurtServer`, past its guards, is about to hurt entity `entity` of type
    /// `kind` by `source` (named as `living_incoming_damage` names it), asked right after
    /// `living_incoming_damage` left the hit standing. It adds what that hook cannot say from a
    /// level: `victim_tamed`, whether a tamable mob (wolf, cat, parrot, horse, llama, camel...)
    /// is tamed (`None` for any other entity, players included), and `victim_owner`, the UUID of
    /// the owner a tamable mob has (`None` for none, or another kind). Set `cancel` and the hit
    /// is dropped as `living_incoming_damage` drops it. A separate hook, because that hook's
    /// level host cannot read a mob's tame state and its signature stays. The level is the hit's:
    /// its blocks, random and own attachments. Server-side.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        cancellable = true,
        host = "level",
        neoforge = "LivingIncomingDamageEvent",
        target = "horizon_client::game::native_hooks::living_incoming_damage_detail::HitLevel<'_>::native_living_incoming_damage_detail"
    )]
    fn living_incoming_damage_detail();
}
