use super::*;

impl GameLevel<'_> {
    /// On an authoritative server, `kind` (`grass` or `mycelium`) spreads from the block at
    /// `from` onto the block at `to`, which would become `after`
    /// (`SpreadingSnowyBlock.randomTick`). Set `canceled` to leave `to` as it is. Asked on every
    /// random tick of a spreading block that found a target: answer fast.
    #[inline(always)]
    pub(in crate::game) fn native_block_growth_cancel(
        &self,
        dimension: LevelDimension,
        kind: &str,
        from: BlockPos,
        to: BlockPos,
        after: BlockStateId,
        canceled: &mut bool,
    ) {
        self.fire_block_growth_cancel(dimension, kind, from, to, after, canceled);
    }
}
