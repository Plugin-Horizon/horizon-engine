//! The `player_teleport_end_gateway_detail` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0531

pub trait Hooks {
    /// A server player is about to travel through the End gateway at `gateway`, asked right after
    /// `player_teleport_end_gateway` let the trip through and before the gateway is used.
    /// `landing` is where the gateway sends them: the exit position of a gateway whose exit is
    /// known, and for a gateway whose exit is not found yet the far point in its direction the
    /// search starts from. `exact` is true when the exit is used as it is; otherwise the game
    /// still searches the blocks around `landing` for a place to stand and the player is held
    /// until it has settled on a nearby block. Set `cancel` and they stay at the entrance:
    /// the gateway is not consumed and its cooldown does not start. Change `landing` and the
    /// player is taken to the block that contains it, centred, with no search around it (`exact` is
    /// then moot); the gateway is still used. A separate hook, because
    /// `player_teleport_end_gateway` names only the gateway and keeps its signature.
    /// Server-side.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        cancellable = true,
        neoforge = "none (NeoForge has no such event)",
        paper = "PlayerTeleportEndGatewayEvent"
    )]
    fn player_teleport_end_gateway_detail();
}
