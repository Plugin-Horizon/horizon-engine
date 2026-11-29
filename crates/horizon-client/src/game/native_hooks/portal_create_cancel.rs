use super::*;

impl Game<'_> {
    /// A Nether portal is about to be built for a dimension travel (`pos` the approximate exit
    /// position it is searched near), or an End platform is about to be made for an arrival
    /// (`pos` the platform origin), in `dimension`. Set `cancel` to build nothing.
    pub(in crate::game) fn native_portal_create_cancel(
        &mut self,
        dimension: &str,
        pos: [i32; 3],
        cancel: &mut bool,
    ) {
        self.fire_portal_create_cancel(dimension, pos, cancel);
    }
}
