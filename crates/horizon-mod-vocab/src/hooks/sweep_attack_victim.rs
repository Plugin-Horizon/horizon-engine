//! The `sweep_attack_victim` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A player's sweep attack (`Player.doSweepAttack`, after `sweep_attack` let it sweep) is
    /// about to hurt `entity` (its id, the one `living_damage_post` names) of type `kind`
    /// (`minecraft:zombie`, `minecraft:armor_stand`), a victim beside the one that was hit. The
    /// hurt follows at once in the same call, so a mod notes the entity here and recognises the
    /// sweep when `living_damage_post` or `entity_damaged_detail` names it next: the damage type
    /// of that hit is `minecraft:player_attack`, as for the blow itself. The attacking player's
    /// state is swapped in (`host.players().acting_player()` names them). Not heard: the
    /// player the sweep hits, and the entity the blow itself hit. Listen-only. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (NeoForge's SweepAttackEvent is asked once for the blow, not for each victim)",
        paper = "EntityDamageEvent"
    )]
    fn sweep_attack_victim(entity: i32, kind: &str);
}
