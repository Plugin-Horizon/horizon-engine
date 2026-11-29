use super::{older_client_block_state_count_of, older_client_block_state_of};

#[test]
fn an_older_clients_block_state_maps_to_this_builds() {
    let own = horizon_core::version::PROTOCOL_VERSION;
    // Own protocol: ids as they are, the pinned count.
    assert_eq!(older_client_block_state_of(own, 1), Some(1));
    assert!(older_client_block_state_count_of(own).unwrap() > 20_000);
    // 1.21.11 (774): air is 0 on both sides, and its palette is a real one.
    assert_eq!(older_client_block_state_of(774, 0), Some(0));
    assert!(older_client_block_state_count_of(774).unwrap() > 20_000);
    // An unknown protocol translates nothing.
    assert_eq!(older_client_block_state_of(1, 0), None);
    assert_eq!(older_client_block_state_count_of(1), None);
}
