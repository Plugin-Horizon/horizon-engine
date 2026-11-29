//! The `living_damage_canceled` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A hit that a `living_incoming_damage` listener canceled: entity `entity` of type `kind`
    /// would have been hurt by `source`, and nothing of `hurtServer` happened (no damage, hurt
    /// sound, knockback or cooldown). `container` is the hit as it stood when it was canceled:
    /// its `new_damage` is what it would have dealt. It is the counterpart of
    /// `living_damage_post`, which a canceled hit never reaches, so a mod that watches a fight
    /// (a bot that must tell a blocked or vetoed hit from a landed one) hears every hit that
    /// ends without health damage because a listener vetoed it. It fires once per canceled hit
    /// and only listens. The level is the hit's: its blocks, random and own attachments.
    #[hook(
        side = "server",
        contract = "listen",
        host = "level",
        neoforge = "LivingIncomingDamageEvent (canceled)",
        cancellable = false,
        target = "horizon_client::game::native_hooks::living_damage_canceled::HitLevel<'_>::native_living_damage_canceled"
    )]
    fn living_damage_canceled();
}
