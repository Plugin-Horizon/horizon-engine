//! A connectionless player (`Host::fake_player`) is listed to the real players like a joined one:
//! a player-list entry (with the profile properties set before the first tick) and, once it is
//! gone, a removal. A client adds a player's entity only with its list entry.
use super::native_guest_turn_tests::with_guests;
use horizon_protocol::packets::play::Clientbound as C;

fn watch(game: &mut super::Game<'_>, conn: u32) -> std::sync::mpsc::Receiver<horizon_client::lan::Out> {
    let (tx, rx) = std::sync::mpsc::channel();
    game.lan
        .as_mut()
        .unwrap()
        .hub
        .guests
        .update_connection(conn, |g| {
            g.sender = horizon_client::lan::PlayerSender::new(tx, Default::default());
        });
    rx
}

fn drain(rx: &std::sync::mpsc::Receiver<horizon_client::lan::Out>) -> Vec<C> {
    use horizon_client::lan::Out;
    let mut bodies = Vec::new();
    while let Ok(out) = rx.try_recv() {
        match out {
            Out::Packet(body) => bodies.push(body),
            Out::Packets(many) => bodies.extend(many),
            Out::Disconnect(_) => {}
        }
    }
    bodies
        .iter()
        .filter_map(|body| {
            let mut r = horizon_protocol::buf::Reader::new(body);
            let id = r.varint().unwrap();
            C::decode(id, r.rest()).ok()
        })
        .collect()
}

fn entries(packets: &[C], uuid: u128) -> Vec<horizon_protocol::packets::play::PlayerInfo> {
    packets
        .iter()
        .filter_map(|p| match p {
            C::PlayerInfoUpdate(u) => Some(u.entries.clone()),
            _ => None,
        })
        .flatten()
        .filter(|e| e.uuid == uuid)
        .collect()
}

#[test]
#[ignore = "daily"]
fn a_fake_player_is_listed_to_viewers_with_its_skin_and_unlisted_when_removed() {
    with_guests(|game| {
        let rx = watch(game, 13);
        drain(&rx);
        game.next_entity = 100;
        let level = game.level(game.dim.id()).unwrap();
        let bot = game.fake_player(level, 1234, "machine").unwrap();
        assert!(game.player_set_profile_property(bot, "textures", "skin-value", None));
        game.tick_lan(false);
        let got = entries(&drain(&rx), 1234);
        assert_eq!(got.len(), 1, "one list entry for the fake player");
        assert_eq!(got[0].name.as_deref(), Some("machine"));
        assert_eq!(got[0].properties.len(), 1);
        assert_eq!(got[0].properties[0].value, "skin-value");
        // Once only.
        game.tick_lan(false);
        assert!(entries(&drain(&rx), 1234).is_empty());
        assert!(game.player_remove_fake(bot));
        let removed = drain(&rx).iter().any(
            |p| matches!(p, C::PlayerInfoRemove(r) if r.uuids == [1234]),
        );
        assert!(removed, "the list entry is removed with the fake player");
    });
}

#[test]
#[ignore = "daily"]
fn a_player_who_joins_later_is_sent_the_fake_player_in_the_list() {
    use horizon_client::lan::{Joined, PlayerSender};
    use horizon_protocol::packets::configuration::ClientInformation;
    with_guests(|game| {
        game.next_entity = 100;
        let level = game.level(game.dim.id()).unwrap();
        game.fake_player(level, 1234, "machine").unwrap();
        game.tick_lan(false);
        let shared = &game.lan.as_ref().unwrap().hub.lan.shared;
        let conn = shared.next_id().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        shared
            .events
            .send(horizon_client::lan::NetEvent::Joined(Box::new(Joined {
                conn,
                uuid: 77,
                name: "newcomer".into(),
                properties: Vec::new(),
                info: ClientInformation::new(8),
                brand: String::new(),
                sender: PlayerSender::new(tx, Default::default()),
                latency: Default::default(),
                address: ([127, 0, 0, 1], 1).into(),
                expected: false,
            })))
            .unwrap();
        game.tick_lan(false);
        let got = entries(&drain(&rx), 1234);
        assert!(!got.is_empty(), "the newcomer's player list has the fake player");
        assert_eq!(got[0].name.as_deref(), Some("machine"));
    });
}
