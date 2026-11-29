use super::*;

impl Game<'_> {
    /// TNT was let through `native_tnt_primed`: its level, player and cause. Set `cancel` to keep
    /// it from priming. Server-side.
    pub(in crate::game) fn native_tnt_primed_detail(
        &mut self,
        dimension: &str,
        player: Option<u128>,
        pos: [i32; 3],
        cause: &str,
        cancel: &mut bool,
    ) {
        self.fire_tnt_primed_detail(dimension, player, pos, cause, cancel);
    }
}
