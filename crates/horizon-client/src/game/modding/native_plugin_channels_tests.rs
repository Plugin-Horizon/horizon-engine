//! Plugin channels against a real server world: registering them, hearing a proxy's message on
//! one, sending one, and the group write a permission provider answers.

use super::native_guest_turn_tests::with_guests;
use horizon_protocol::packets::{
    configuration::CustomPayload, play::Clientbound, play::Serverbound as S,
};
use mod_api::{
    Hooks, Identifier, ModEntry, PermissionError, PermissionGroupWriteEvent, PluginChannelError,
    PluginMessageEvent, ServerHost,
};
use std::sync::{Arc, Mutex, atomic::AtomicUsize, mpsc};

fn id(text: &str) -> Identifier {
    Identifier::parse(text).unwrap()
}

/// (player, channel, bytes) of each message heard.
type Heard = Arc<Mutex<Vec<(u128, String, Vec<u8>)>>>;

struct Bridge(Heard);
#[mod_api::__subscriptions]
impl Hooks for Bridge {
    fn plugin_message(&self, _: &mut dyn ServerHost, event: &mut PluginMessageEvent<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.player, event.channel.to_owned(), event.data.to_vec()));
    }
}

/// Gives guest 12 a connection whose packets the test reads.
fn watch(game: &mut crate::game::Game<'_>) -> mpsc::Receiver<horizon_client::lan::Out> {
    let (tx, rx) = mpsc::channel();
    game.lan
        .as_mut()
        .unwrap()
        .hub
        .update_guest(12, |g| {
            g.sender = horizon_client::lan::PlayerSender::new(tx, Arc::new(AtomicUsize::new(0)));
        })
        .unwrap();
    rx
}

/// The custom payloads (channel, bytes) that reached guest 12's connection.
fn payloads(
    game: &crate::game::Game<'_>,
    rx: &mpsc::Receiver<horizon_client::lan::Out>,
) -> Vec<(String, Vec<u8>)> {
    for g in &game.lan.as_ref().unwrap().hub.guests {
        g.sender.flush();
    }
    let mut found = Vec::new();
    for sent in rx.try_iter() {
        let bodies = match sent {
            horizon_client::lan::Out::Packet(p) => vec![p],
            horizon_client::lan::Out::Packets(p) => p,
            horizon_client::lan::Out::Disconnect(_) => panic!("unexpected disconnect"),
        };
        for body in bodies {
            let mut reader = horizon_protocol::buf::Reader::new(&body);
            let id = reader.varint().unwrap();
            if let Ok(Clientbound::CustomPayload(p)) = Clientbound::decode(id, reader.rest()) {
                found.push((p.channel, p.data));
            }
        }
    }
    found
}

fn payload(channel: &str, data: &[u8]) -> S {
    S::CustomPayload(CustomPayload {
        channel: channel.to_owned(),
        data: data.to_vec(),
    })
}

#[test]
#[ignore = "daily"]
fn a_channel_is_registered_once_and_vanilla_and_engine_namespaces_are_refused() {
    with_guests(|game| {
        assert_eq!(game.register_plugin_channel(&id("garden:bridge")), Ok(true));
        assert_eq!(
            game.register_plugin_channel(&id("garden:bridge")),
            Ok(false)
        );
        for reserved in ["minecraft:register", "horizon:mod_net"] {
            assert_eq!(
                game.register_plugin_channel(&id(reserved)),
                Err(PluginChannelError::Reserved)
            );
        }
        for n in 0..127 {
            assert_eq!(
                game.register_plugin_channel(&id(&format!("garden:c{n}"))),
                Ok(true)
            );
        }
        assert_eq!(
            game.register_plugin_channel(&id("garden:one_too_many")),
            Err(PluginChannelError::TooManyChannels)
        );
        // The server closing forgets them.
        game.reset_plugin_channels();
        assert_eq!(game.register_plugin_channel(&id("garden:bridge")), Ok(true));
    });
}

#[test]
#[ignore = "daily"]
fn a_message_on_a_registered_channel_is_heard_and_any_other_is_dropped() {
    let heard = Heard::default();
    let mods: mod_api::Mods = vec![ModEntry::new("bridge", Box::new(Bridge(heard.clone())))].into();
    mod_platform::testing::with_mods(mods, || {
        with_guests(|game| {
            game.register_plugin_channel(&id("garden:bridge")).unwrap();
            game.lan_guest_packet(12, payload("garden:bridge", b"hello"));
            game.lan_guest_packet(12, payload("garden:other", b"ignored"));
            // A dead player's connection still carries a proxy's message.
            game.lan
                .as_mut()
                .unwrap()
                .hub
                .update_guest(12, |g| g.dead = true)
                .unwrap();
            game.lan_guest_packet(12, payload("garden:bridge", b"again"));
            assert_eq!(
                *heard.lock().unwrap(),
                [
                    (12, "garden:bridge".to_owned(), b"hello".to_vec()),
                    (12, "garden:bridge".to_owned(), b"again".to_vec()),
                ]
            );
        });
    });
}

#[test]
#[ignore = "daily"]
fn a_message_is_sent_on_a_registered_channel_only_and_a_joining_player_is_told_the_channels() {
    with_guests(|game| {
        let rx = watch(game);
        let player = game.player(12).unwrap();
        let bridge = id("garden:bridge");
        assert_eq!(
            game.player_send_plugin_message(player, &bridge, b"x"),
            Err(PluginChannelError::NotRegistered)
        );
        game.register_plugin_channel(&bridge).unwrap();
        // Everyone online hears of the new channel.
        assert_eq!(
            payloads(game, &rx),
            [("minecraft:register".to_owned(), b"garden:bridge".to_vec())]
        );
        assert_eq!(
            game.player_send_plugin_message(player, &bridge, b"\x00\x07hi"),
            Ok(())
        );
        assert_eq!(
            payloads(game, &rx),
            [("garden:bridge".to_owned(), b"\x00\x07hi".to_vec())]
        );
        let limit = horizon_protocol::packets::custom_payload::CLIENTBOUND_LIMIT;
        assert_eq!(
            game.player_send_plugin_message(player, &bridge, &vec![0; limit + 1]),
            Err(PluginChannelError::TooLarge {
                size: limit as u64 + 1,
                limit: limit as u64
            })
        );
        game.register_plugin_channel(&id("garden:two")).unwrap();
        payloads(game, &rx);
        let (uuid, name) = game
            .lan
            .as_ref()
            .unwrap()
            .hub
            .guest(12)
            .map(|g| (g.uuid, g.name.clone()))
            .unwrap();
        game.announce_login(uuid, &name);
        assert_eq!(
            payloads(game, &rx),
            [(
                "minecraft:register".to_owned(),
                b"garden:bridge\0garden:two".to_vec()
            )]
        );
    });
}

/// A permission provider that answers group writes: it applies only the group `vip`.
struct Provider(Arc<Mutex<Vec<(String, String, Option<u128>, u128, String, bool)>>>);
#[mod_api::__subscriptions]
impl Hooks for Provider {
    fn permission_group_write(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PermissionGroupWriteEvent<'_>,
    ) -> Option<bool> {
        self.0.lock().unwrap().push((
            event.handler.to_owned(),
            event.provider.to_owned(),
            event.online,
            event.uuid,
            event.group.to_owned(),
            event.add,
        ));
        Some(event.group == "vip")
    }
}

#[test]
#[ignore = "daily"]
fn a_group_write_is_answered_by_the_provider_alone() {
    let asked = Arc::default();
    let mods: mod_api::Mods = vec![ModEntry::new(
        "garden",
        Box::new(Provider(Arc::clone(&asked))),
    )]
    .into();
    mod_platform::testing::with_mods(mods, || {
        with_guests(|game| {
            // The built-in handler has no groups and no provider: nothing is asked.
            game.permission_service.finish_gathering(None);
            assert_eq!(game.permission_group_add(12, "vip"), Ok(false));
            assert!(asked.lock().unwrap().is_empty());
            let mut service = super::permission_service::PermissionService::new();
            super::handler::gather_handlers(
                &mut service,
                &[("garden.policy", "garden")],
                "garden.policy",
            )
            .unwrap();
            game.permission_service = service;
            assert_eq!(game.permission_group_add(12, "vip"), Ok(true));
            assert_eq!(game.permission_group_remove(99, "other"), Ok(false));
            assert_eq!(
                game.permission_group_add(12, ""),
                Err(PermissionError::InvalidInput)
            );
            assert_eq!(
                *asked.lock().unwrap(),
                [
                    (
                        "garden.policy".to_owned(),
                        "garden".to_owned(),
                        Some(12),
                        12,
                        "vip".to_owned(),
                        true
                    ),
                    (
                        "garden.policy".to_owned(),
                        "garden".to_owned(),
                        None,
                        99,
                        "other".to_owned(),
                        false
                    ),
                ]
            );
        });
    });
}
