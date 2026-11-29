//! The `pressure_plate_change_detail` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0620

pub trait Hooks {
    /// As `pressure_plate_change`, naming who presses the plate: `entities` are the ids of the
    /// entities on it when its signal is about to change from `from` to `to` (the ones leaving
    /// are already gone, so an empty list means the plate is releasing). The players, mobs and
    /// other entities of the level are listed; a fishing hook or lightning has no id and is left
    /// out. Asked after `pressure_plate_change` let the change through; set `cancel` to keep the
    /// plate as it was: no new signal, neighbour update, sound or game event. A separate hook,
    /// because `pressure_plate_change` keeps its published signature. Server-side, on
    /// authoritative levels only.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        cancellable = true,
        neoforge = "none (vanilla BasePressurePlateBlock.checkPressed; NeoForge adds no event for it)",
        paper = "PlayerInteractEvent (Action.PHYSICAL)",
        target = "horizon_client::game::native_hooks::base::GameLevel<'_>::native_pressure_plate_change_detail"
    )]
    fn pressure_plate_change_detail(
        dimension: LevelDimension,
        pos: BlockPos,
        state: BlockState,
        from: i32,
        to: i32,
        entities: &[u32],
        cancel: &mut bool,
    );
}
