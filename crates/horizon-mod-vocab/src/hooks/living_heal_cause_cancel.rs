//! The `living_heal_cause_cancel` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A living entity is about to heal by `amount`, after `living_heal` let the heal through, and
    /// `cause` says why: `regeneration` (peaceful natural regeneration), `satiated` (food
    /// saturation), `magic` (an instant health effect) or `other` (a mob's heal from any other
    /// source). Set `cancel` and the heal does not happen and `living_heal_cause` is not heard. A
    /// separate hook, because `living_heal_cause` only listens and keeps its published signature.
    /// `entity` is the affected entity's network id. Server and client loops, as `living_heal`.
    /// Paper's cancellable `EntityRegainHealthEvent` carries a regain reason, which this mirrors.
    #[hook(
        side = "both",
        contract = "cancel",
        out = "cancel",
        context = "loop",
        cancellable = true,
        neoforge = "none (LivingHealEvent has no cause)",
        target = "horizon_client_lib::hunger::native_living_heal_cause_cancel"
    )]
    fn living_heal_cause_cancel();
}
