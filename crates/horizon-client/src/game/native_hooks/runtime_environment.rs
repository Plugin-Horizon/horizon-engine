//! Metadata reads use the bootstrap snapshot, never the world's logical side.
use super::Game;

impl Game<'_> {
    pub(in crate::game) fn dist(&self) -> mod_api::Dist {
        crate::entry::runtime_environment::get().dist()
    }
    pub(in crate::game) fn game_version(&self) -> &'static str {
        crate::entry::runtime_environment::get().game_version()
    }
    pub(in crate::game) fn server_data_version(&self) -> i32 {
        horizon_core::version::DATA_VERSION
    }
    pub(in crate::game) fn game_protocol_version(&self) -> i32 {
        horizon_core::version::PROTOCOL_VERSION
    }
    pub(in crate::game) fn protocol_name(&self, protocol: i32) -> Option<&'static str> {
        protocol_name_of(protocol)
    }
    pub(in crate::game) fn older_client_block_state(&self, protocol: i32, client_state: i32) -> Option<i32> {
        older_client_block_state_of(protocol, client_state)
    }
    pub(in crate::game) fn older_client_block_state_count(&self, protocol: i32) -> Option<u32> {
        older_client_block_state_count_of(protocol)
    }
    pub(in crate::game) fn horizon_version(&self) -> &'static str {
        crate::entry::runtime_environment::get().horizon_version()
    }
    pub(in crate::game) fn game_tests_enabled(&self) -> bool {
        crate::entry::runtime_environment::get().game_tests_enabled()
    }
}

/// The version name of `protocol`: only this build's own protocol has one (`WorldVersion.name()`).
pub(crate) fn protocol_name_of(protocol: i32) -> Option<&'static str> {
    (protocol == horizon_core::version::PROTOCOL_VERSION).then_some(horizon_core::version::VANILLA_VERSION)
}

/// This build's id of an older client's block state (`ServerVersion::block_state_from_client`).
pub(crate) fn older_client_block_state_of(protocol: i32, client_state: i32) -> Option<i32> {
    if protocol == horizon_core::version::PROTOCOL_VERSION {
        return (client_state >= 0).then_some(client_state);
    }
    horizon_protocol::adapter::ServerVersion::from_protocol(protocol)?.block_state_from_client(client_state)
}

/// The block state count of the release `protocol` (its `Ids::states`), None when no adapter translates it.
pub(crate) fn older_client_block_state_count_of(protocol: i32) -> Option<u32> {
    if protocol == horizon_core::version::PROTOCOL_VERSION {
        return Some(ids_pinned_count());
    }
    horizon_protocol::adapter::ServerVersion::from_protocol(protocol)?.ids().map(|ids| ids.states.0)
}

/// This build's own block state count, as every older release's table states it (`Ids::states.1`).
fn ids_pinned_count() -> u32 {
    horizon_protocol::adapter::ServerVersion::ALL
        .into_iter()
        .find_map(|v| v.ids())
        .map_or(0, |ids| ids.states.1)
}

#[cfg(test)]
#[path = "runtime_environment/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "runtime_environment/server_data_version_tests.rs"]
mod server_data_version_tests;

#[cfg(test)]
#[path = "runtime_environment/protocol_version_tests.rs"]
mod protocol_version_tests;

#[cfg(test)]
#[path = "runtime_environment/older_client_block_state_tests.rs"]
mod older_client_block_state_tests;
