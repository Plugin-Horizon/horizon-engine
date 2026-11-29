use super::*;

impl GameLevel<'_> {
    /// On an authoritative server, a block physics process is about to act on the block at `pos`
    /// in state `block`; `source` is `falling` (a gravity block starts to fall). Set `canceled`
    /// to leave the block as it is. Falling blocks ask on every scheduled tick of one with
    /// nothing below it: answer fast.
    #[inline(always)]
    pub(in crate::game) fn native_block_physics_cancel(
        &self,
        dimension: LevelDimension,
        pos: BlockPos,
        block: BlockStateId,
        source: &str,
        canceled: &mut bool,
    ) {
        self.fire_block_physics_cancel(dimension, pos, block, source, canceled);
    }
}
