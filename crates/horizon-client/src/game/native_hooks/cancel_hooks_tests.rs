#[cfg(test)]
mod tests {
    use crate::game::native_entity_refs::tests::with_game;
    use crate::items::ItemStack;
    use mod_api::{Flow, Hooks, ModEntry, ServerHost};
    use mod_platform::testing::with_mods;
    use std::sync::{Arc, Mutex};

    /// Cancels `portal_create_cancel` and `armor_equip_cancel`, denies `player_build_check` for
    /// `break`, and records what it was asked.
    struct Guard(Arc<Mutex<Vec<String>>>);
    #[mod_api::__subscriptions]
    impl Hooks for Guard {
        fn portal_create_cancel(
            &self,
            _host: &mut dyn ServerHost,
            event: &mut mod_api::PortalCreateCancelEvent<'_>,
        ) -> Flow {
            self.0
                .lock()
                .unwrap()
                .push(format!("portal {} {:?}", event.dimension, event.pos));
            event.cancelled = true;
            Flow::Continue
        }
        fn player_teleport_end_gateway_detail(
            &self,
            _host: &mut dyn ServerHost,
            event: &mut mod_api::PlayerTeleportEndGatewayDetailEvent<'_>,
        ) -> Flow {
            self.0.lock().unwrap().push(format!(
                "gateway {:?} {:?} {}",
                event.gateway, event.landing, event.exact
            ));
            // Pulls a landing outside x 500 back to it.
            event.landing[0] = event.landing[0].min(500.5);
            event.cancelled = event.landing[1] > 100.0;
            Flow::Continue
        }
        fn mob_effect_apply_cancel(
            &self,
            _host: &mut dyn ServerHost,
            event: &mut mod_api::MobEffectApplyCancelEvent<'_>,
        ) -> Flow {
            self.0.lock().unwrap().push(format!(
                "effect {} {} {} {}",
                event.entity, event.effect, event.amplifier, event.source
            ));
            event.cancelled = event.source == "conduit";
            Flow::Continue
        }
        fn armor_equip_cancel(
            &self,
            _host: &mut dyn ServerHost,
            event: &mut mod_api::ArmorEquipCancelEvent<'_>,
        ) -> Flow {
            self.0
                .lock()
                .unwrap()
                .push(format!("armor {} {}", event.slot, event.source));
            event.cancelled = true;
            Flow::Continue
        }
        fn living_heal_cause_cancel(
            &self,
            _context: &dyn mod_api::LoopContext,
            event: &mut mod_api::LivingHealCauseCancelEvent<'_>,
        ) -> Flow {
            self.0.lock().unwrap().push(format!(
                "heal {} {} {}",
                event.entity, event.cause, event.amount
            ));
            event.cancelled = event.cause == "magic";
            Flow::Continue
        }
        fn player_build_check(
            &self,
            _host: &mut dyn ServerHost,
            event: &mut mod_api::PlayerBuildCheckEvent<'_>,
        ) -> Flow {
            event.cancelled = event.action == "break";
            Flow::Continue
        }
    }

    /// A mod's `portal_create_cancel` is asked with the dimension and position and can refuse;
    /// with no mod nothing is refused.
    #[test]
    #[ignore = "daily"]
    fn portal_create_cancel_is_asked_and_refuses() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        with_mods(
            vec![ModEntry::new("guard", Box::new(Guard(seen.clone())))].into(),
            || {
                with_game(|game| {
                    let mut cancel = false;
                    game.native_portal_create_cancel(
                        "minecraft:the_nether",
                        [1, 2, 3],
                        &mut cancel,
                    );
                    assert!(cancel);
                });
            },
        );
        assert_eq!(
            seen.lock().unwrap()[0],
            "portal minecraft:the_nether [1, 2, 3]"
        );
        with_mods(Vec::new().into(), || {
            with_game(|game| {
                let mut cancel = false;
                game.native_portal_create_cancel("minecraft:the_end", [0, 0, 0], &mut cancel);
                assert!(!cancel);
            });
        });
    }

    /// `player_teleport_end_gateway_detail` is asked with the gateway and the landing and can
    /// move it or refuse; with no mod nothing is refused.
    #[test]
    #[ignore = "daily"]
    fn player_teleport_end_gateway_detail_is_asked_and_refuses() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        with_mods(
            vec![ModEntry::new("guard", Box::new(Guard(seen.clone())))].into(),
            || {
                with_game(|game| {
                    let mut cancel = false;
                    let mut landing = [1000.5, 64.0, 3.5];
                    game.native_player_teleport_end_gateway_detail(
                        1,
                        "a",
                        [10, 75, 0],
                        &mut landing,
                        true,
                        &mut cancel,
                    );
                    assert!(!cancel);
                    assert_eq!(landing, [500.5, 64.0, 3.5], "the mod moved the landing");
                    game.native_player_teleport_end_gateway_detail(
                        1,
                        "a",
                        [10, 75, 0],
                        &mut [1000.5, 150.0, 3.5],
                        false,
                        &mut cancel,
                    );
                    assert!(cancel);
                });
            },
        );
        assert_eq!(
            *seen.lock().unwrap(),
            [
                "gateway [10, 75, 0] [1000.5, 64.0, 3.5] true",
                "gateway [10, 75, 0] [1000.5, 150.0, 3.5] false"
            ]
        );
        with_mods(Vec::new().into(), || {
            with_game(|game| {
                let mut cancel = false;
                game.native_player_teleport_end_gateway_detail(
                    1,
                    "a",
                    [0, 0, 0],
                    &mut [0.0, 0.0, 0.0],
                    true,
                    &mut cancel,
                );
                assert!(!cancel);
            });
        });
    }

    /// `mob_effect_apply_cancel` is asked with the entity, effect, amplifier and source, and a
    /// player's effect from a refused source is not stored; with no mod nothing is refused.
    #[test]
    #[ignore = "daily"]
    fn mob_effect_apply_cancel_is_asked_and_refuses() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        with_mods(
            vec![ModEntry::new("guard", Box::new(Guard(seen.clone())))].into(),
            || {
                with_game(|game| {
                    let mut cancel = false;
                    game.native_mob_effect_apply_cancel(7, "speed", 1, "potion", &mut cancel);
                    assert!(!cancel);
                    assert!(game.effect_source_allowed(7, "water_breathing", 0, "potion"));
                    assert!(!game.effect_source_allowed(7, "conduit_power", 0, "conduit"));
                    game.player = Some(
                        horizon_client::motion::PlayerMotion::new(
                            game.motion,
                            horizon_core::geometry::Vec3::ZERO,
                        )
                        .unwrap(),
                    );
                    let id = game.player.as_ref().unwrap().entity_id as i32;
                    let effect = horizon_client::effects::EffectInstance::new("speed", 100, 0);
                    assert!(!game.add_player_effect_from(effect, "conduit"));
                    assert!(game.potions.effects.get("speed").is_none());
                    let effect = horizon_client::effects::EffectInstance::new("speed", 100, 0);
                    assert!(game.add_player_effect_from(effect, "potion"));
                    assert!(game.potions.effects.get("speed").is_some());
                    let asked = seen.lock().unwrap();
                    assert!(asked.contains(&format!("effect {id} speed 0 conduit")));
                    assert!(asked.contains(&format!("effect {id} speed 0 potion")));
                });
            },
        );
        assert_eq!(seen.lock().unwrap()[0], "effect 7 speed 1 potion");
        with_mods(Vec::new().into(), || {
            with_game(|game| {
                assert!(game.effect_source_allowed(7, "speed", 0, "conduit"));
            });
        });
    }

    /// `armor_equip_cancel` is asked with the slot and source and can refuse.
    #[test]
    #[ignore = "daily"]
    fn armor_equip_cancel_is_asked_and_refuses() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        with_mods(
            vec![ModEntry::new("guard", Box::new(Guard(seen.clone())))].into(),
            || {
                with_game(|game| {
                    let mut cancel = false;
                    let helmet = ItemStack::new("minecraft:iron_helmet", 1);
                    game.native_armor_equip_cancel(1, "head", &helmet, "hand", &mut cancel);
                    assert!(cancel);
                });
            },
        );
        assert_eq!(seen.lock().unwrap()[0], "armor head hand");
    }

    /// `player_can_build_at` is `None` with nobody listening, and with a guard it is the sum of
    /// the answers: denied for `break`, allowed for `place`.
    #[test]
    #[ignore = "daily"]
    fn player_can_build_at_sums_the_protection_answers() {
        with_mods(Vec::new().into(), || {
            with_game(|game| {
                assert_eq!(
                    game.native_player_can_build_at(1, "minecraft:overworld", [0, 64, 0], "break"),
                    None
                );
            });
        });
        let seen = Arc::new(Mutex::new(Vec::new()));
        with_mods(
            vec![ModEntry::new("guard", Box::new(Guard(seen)))].into(),
            || {
                with_game(|game| {
                    let at = |game: &mut crate::game::Game<'_>, action| {
                        game.native_player_can_build_at(
                            1,
                            "minecraft:overworld",
                            [0, 64, 0],
                            action,
                        )
                    };
                    assert_eq!(at(game, "break"), Some(false));
                    assert_eq!(at(game, "place"), Some(true));
                });
            },
        );
    }

    /// `living_heal_cause_cancel` is asked with the entity, cause and amount, and refuses only
    /// the `magic` cause; with no mod nothing is refused.
    #[test]
    #[ignore = "daily"]
    fn living_heal_cause_cancel_is_asked_and_refuses() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        with_mods(
            vec![ModEntry::new("guard", Box::new(Guard(seen.clone())))].into(),
            || {
                with_game(|game| {
                    crate::entry::install_client_hooks();
                    let ask = |game: &crate::game::Game<'_>, cause| {
                        let mut cancel = false;
                        horizon_client::hunger::native_living_heal_cause_cancel(
                            &game.loop_context,
                            7,
                            cause,
                            2.0,
                            &mut cancel,
                        );
                        cancel
                    };
                    assert!(ask(game, "magic"));
                    assert!(!ask(game, "regeneration"));
                });
            },
        );
        assert_eq!(seen.lock().unwrap()[0], "heal 7 magic 2");
        with_mods(Vec::new().into(), || {
            with_game(|game| {
                crate::entry::install_client_hooks();
                let mut cancel = false;
                horizon_client::hunger::native_living_heal_cause_cancel(
                    &game.loop_context,
                    7,
                    "magic",
                    2.0,
                    &mut cancel,
                );
                assert!(!cancel);
            });
        });
    }
}
