//! The `mob_effect_apply_cancel` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0610

pub trait Hooks {
    /// A living entity `entity` (its network id) is about to get the effect `effect` (its id as
    /// the game names it: `speed`, `water_breathing`, a content mod's `mod:name`) at `amplifier`
    /// from `source`, asked before the effect is stored (`LivingEntity.addEffect`, after the
    /// `mob_effect_applicable` check). `source` is
    /// `conduit` (a conduit's power), `beacon` (a beacon's primary or secondary power),
    /// `potion` (a drunk, splashed or lingering potion, and a tipped arrow's effect) or `other`
    /// (a command, food, the game's own effects). Set `cancel` and the entity does not get it:
    /// nothing changes on it and `mob_effect_added` is not told. Instant effects (healing,
    /// harming) are not asked. Server-side. Paper's `EntityPotionEffectEvent` names the
    /// cause of every effect change; this hook asks only for the additions the sources above
    /// make, and a separate hook keeps `mob_effect_applicable` and `mob_effect_added` unchanged.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        cancellable = true,
        neoforge = "none (NeoForge has no such event)",
        paper = "EntityPotionEffectEvent"
    )]
    fn mob_effect_apply_cancel();
}
