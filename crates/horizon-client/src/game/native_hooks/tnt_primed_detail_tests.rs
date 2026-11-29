#[cfg(test)]
mod tests {
    use mod_api::{Flow, Hooks, ModEntry, ServerHost, TntPrimedDetailEvent, TntPrimedEvent};
    use std::sync::{Arc, Mutex};

    type Heard = Vec<(String, Option<u128>, [i32; 3], String)>;
    struct Probe(Arc<Mutex<Heard>>);
    #[mod_api::__subscriptions]
    impl Hooks for Probe {
        /// Refuses the TNT at x 99.
        fn tnt_primed(&self, _: &mut dyn ServerHost, event: &mut TntPrimedEvent) -> Flow {
            if event.pos[0] == 99 {
                Flow::Cancel
            } else {
                Flow::Continue
            }
        }
        /// Records what it hears; refuses the TNT at x 50.
        fn tnt_primed_detail(
            &self,
            _: &mut dyn ServerHost,
            event: &mut TntPrimedDetailEvent<'_>,
        ) -> Flow {
            self.0.lock().unwrap().push((
                event.dimension.to_string(),
                event.player,
                event.pos,
                event.cause.to_string(),
            ));
            event.cancelled = event.pos[0] == 50;
            Flow::Continue
        }
    }

    /// A prime a mod let through is told with its level and cause and can be refused; a refused one is not told.
    #[test]
    #[ignore = "daily"]
    fn a_primed_tnt_is_told_with_its_level_and_cause() {
        let heard = Arc::new(Mutex::new(Vec::new()));
        let mods: mod_api::Mods = vec![ModEntry::new(
            "tnt-probe",
            Box::new(Probe(Arc::clone(&heard))),
        )]
        .into();
        mod_platform::testing::with_mods(mods, || {
            crate::game::native_entity_refs::tests::with_game(|game| {
                let at = |x| horizon_core::position::BlockPos::new(x, 64, 3);
                assert!(game.tnt_prime_allowed(at(1), "redstone"));
                assert!(!game.tnt_prime_allowed(at(99), "fire"));
                game.lan_acting_uuid = Some(7);
                assert!(game.tnt_prime_allowed(at(2), "item"));
                // An arrow's shooter is the player, whoever else is acting.
                assert!(game.tnt_prime_allowed_by(at(3), "projectile", Some(9)));
                // The detail hook's cancel refuses the prime too.
                assert!(!game.tnt_prime_allowed(at(50), "dispenser"));
                let dimension = game.dim.id().to_owned();
                assert_eq!(
                    *heard.lock().unwrap(),
                    [
                        (dimension.clone(), None, [1, 64, 3], "redstone".to_owned()),
                        (dimension.clone(), Some(7), [2, 64, 3], "item".to_owned()),
                        (
                            dimension.clone(),
                            Some(9),
                            [3, 64, 3],
                            "projectile".to_owned()
                        ),
                        (dimension, Some(7), [50, 64, 3], "dispenser".to_owned()),
                    ]
                );
            });
        });
    }
}
