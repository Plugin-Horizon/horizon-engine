//! The `ender_pearl_hurt_detail` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0510

pub trait Hooks {
    /// Whether a player's pearl hurts its `owner`, heard after `ender_pearl_teleport` and
    /// `ender_pearl_teleport_detail` when neither cancelled the teleport and the owner is about to be
    /// moved. `hurt` starts `true`: set it `false` and the owner takes no fall damage, and so no
    /// hurt animation, invulnerability frames, damage event or sound (a damage of `0` in
    /// `ender_pearl_teleport` still runs the hurt path). Separate from
    /// `ender_pearl_teleport_detail`, which carries the position and motion flags but has no damage
    /// output. `pearl` is the projectile id. Only a player's pearl is heard. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (NeoForge's EntityTeleportEvent.EnderPearl has a damage field, not a skip)",
        paper = "PlayerTeleportEvent (ENDER_PEARL)",
        cancellable = false
    )]
    fn ender_pearl_hurt_detail(owner: EntityRef, pearl: u32, hurt: &mut bool);
}
