use super::*;

impl Game<'_> {
    /// The ender dragon `entity` was killed in `dimension`: the exit portal of the End is about to
    /// be placed around `pos`. Set `cancel` to place nothing. Server-side.
    pub(in crate::game) fn native_portal_create_entity_cancel(
        &mut self,
        dimension: &str,
        pos: [i32; 3],
        entity: u32,
        cancel: &mut bool,
    ) {
        self.fire_portal_create_entity_cancel(dimension, pos, entity, cancel);
    }
}
