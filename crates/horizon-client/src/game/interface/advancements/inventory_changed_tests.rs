//! Run alone with private prepared resources: installs process-wide trait mods.
use crate::game::*;
use horizon_client::chunk::Chunk;
use mod_api::{Flow, Hooks, PlayerInventoryChangedEvent, PlayerOversizeStackEvent, ServerHost};
use std::sync::Mutex;

type Heard = (u128, Vec<Option<(String, u32)>>);

#[derive(Default)]
struct Probe {
    heard: Arc<Mutex<Vec<Heard>>>,
}
#[mod_api::__subscriptions]
impl Hooks for Probe {
    fn player_inventory_changed(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerInventoryChangedEvent<'_>,
    ) {
        let stacks = event
            .stacks
            .iter()
            .map(|s| {
                s.as_ref().map(|s| {
                    (
                        mod_api::__private::item_key_id(s.item())
                            .unwrap()
                            .to_owned(),
                        s.count(),
                    )
                })
            })
            .collect();
        self.heard.lock().unwrap().push((event.player, stacks));
    }
}

#[test]
#[ignore = "daily"]
fn a_changed_inventory_is_heard_once_with_its_41_slots() {
    crate::game::in_own_process(
        "game::advancements::inventory_changed_tests::a_changed_inventory_is_heard_once_with_its_41_slots",
        a_changed_inventory_is_heard_once_with_its_41_slots_isolated,
    );
}

fn a_changed_inventory_is_heard_once_with_its_41_slots_isolated() {
    crate::game::native_entity_refs::tests::with_game(|game| {
        let probe = Probe::default();
        let heard_values = probe.heard.clone();
        mod_platform::testing::with_mods(
            vec![mod_api::ModEntry::new("inventory_watch", Box::new(probe))].into(),
            || {
                game.world = World::new(game.res.facts().air, 1);
                game.world
                    .chunks
                    .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
                game.player =
                    Some(PlayerMotion::new(game.motion, Vec3::new(0.5, 64.0, 0.5)).unwrap());
                let me = game.native_acting_id();
                let heard = || std::mem::take(&mut *heard_values.lock().unwrap());

                // The first check after joining reports what the player holds.
                game.check_inventory_trigger();
                let first = heard();
                assert_eq!(first.len(), 1);
                assert_eq!(first[0].0, me);
                assert_eq!(first[0].1.len(), 41);
                assert!(first[0].1.iter().all(Option::is_none));

                // Nothing changed: nothing heard.
                game.check_inventory_trigger();
                assert!(heard().is_empty());

                // An item picked up is heard once, in its slot.
                game.inventory[4] = Some(ItemStack::new("minecraft:diamond", 3));
                game.check_inventory_trigger();
                game.check_inventory_trigger();
                let added = heard();
                assert_eq!(added.len(), 1);
                assert_eq!(added[0].1[4], Some(("minecraft:diamond".into(), 3)));

                // Armour feet to head (36..40), the off hand at 40.
                game.armor[3] = Some(ItemStack::new("minecraft:iron_boots", 1));
                game.armor[0] = Some(ItemStack::new("minecraft:iron_helmet", 1));
                game.offhand = Some(ItemStack::new("minecraft:shield", 1));
                game.check_inventory_trigger();
                let worn = heard();
                assert_eq!(worn.len(), 1);
                let slots = &worn[0].1;
                assert_eq!(slots[36], Some(("minecraft:iron_boots".into(), 1)));
                assert_eq!(slots[39], Some(("minecraft:iron_helmet".into(), 1)));
                assert_eq!(slots[40], Some(("minecraft:shield".into(), 1)));
                assert_eq!(slots[4], Some(("minecraft:diamond".into(), 3)));

                // A count change is a change.
                game.inventory[4].as_mut().unwrap().count = 1;
                game.check_inventory_trigger();
                assert_eq!(heard()[0].1[4], Some(("minecraft:diamond".into(), 1)));
            },
        );
    });
}

#[test]
fn the_slots_follow_inventory_numbering() {
    let mut inventory = vec![None; 36];
    inventory[0] = Some(ItemStack::new("minecraft:stone", 1));
    let armor = [
        Some(ItemStack::new("minecraft:iron_helmet", 1)),
        None,
        None,
        Some(ItemStack::new("minecraft:iron_boots", 1)),
    ];
    let offhand = Some(ItemStack::new("minecraft:shield", 1));
    let slots = super::inventory_slots(&inventory, &armor, &offhand);
    assert_eq!(slots.len(), 41);
    assert_eq!(slots[0].as_ref().map(|s| &*s.item), Some("minecraft:stone"));
    assert_eq!(
        slots[36].as_ref().map(|s| &*s.item),
        Some("minecraft:iron_boots")
    );
    assert_eq!(
        slots[39].as_ref().map(|s| &*s.item),
        Some("minecraft:iron_helmet")
    );
    assert_eq!(
        slots[40].as_ref().map(|s| &*s.item),
        Some("minecraft:shield")
    );
    // A short inventory is padded, never shifted into the armour.
    assert_eq!(super::inventory_slots(&[], &armor, &None).len(), 41);
}

#[test]
fn empty_inventory_hashes_to_zero_and_starts_unseen() {
    use std::hash::{Hash, Hasher};
    let mut h = horizon_core::fast_hash::FxHasher::default();
    for _ in 0..41 {
        Option::<(&str, u32)>::None.hash(&mut h);
    }
    assert_eq!(h.finish(), 0);
    let state = super::AdvState::default();
    assert_eq!(state.last_inventory, None);
    assert_ne!(state.last_inventory, Some(0));
}

/// Refuses the stacks of `minecraft:stone` (a mod's rule for an "infinite stack") and records
/// every oversize stack it was asked about.
#[derive(Default)]
struct OversizeProbe {
    asked: Arc<Mutex<Vec<(i32, String, i32, i32)>>>,
    changed: Arc<Mutex<Vec<Vec<bool>>>>,
}
#[mod_api::__subscriptions]
impl Hooks for OversizeProbe {
    fn player_oversize_stack(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerOversizeStackEvent<'_>,
    ) -> Flow {
        self.asked.lock().unwrap().push((
            event.slot,
            event.item.to_owned(),
            event.count,
            event.max,
        ));
        event.cancelled = event.item == "minecraft:stone";
        Flow::Continue
    }
    fn player_inventory_changed(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerInventoryChangedEvent<'_>,
    ) {
        self.changed
            .lock()
            .unwrap()
            .push(event.stacks.iter().map(Option::is_some).collect());
    }
}

#[test]
#[ignore = "daily"]
fn an_oversize_stack_is_asked_about_and_removed_when_refused() {
    crate::game::in_own_process(
        "game::advancements::inventory_changed_tests::an_oversize_stack_is_asked_about_and_removed_when_refused",
        an_oversize_stack_is_asked_about_and_removed_when_refused_isolated,
    );
}

fn an_oversize_stack_is_asked_about_and_removed_when_refused_isolated() {
    crate::game::native_entity_refs::tests::with_game(|game| {
        let probe = OversizeProbe::default();
        let (asked, changed) = (probe.asked.clone(), probe.changed.clone());
        mod_platform::testing::with_mods(
            vec![mod_api::ModEntry::new("oversize_watch", Box::new(probe))].into(),
            || {
                game.world = World::new(game.res.facts().air, 1);
                game.world
                    .chunks
                    .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
                game.player =
                    Some(PlayerMotion::new(game.motion, Vec3::new(0.5, 64.0, 0.5)).unwrap());
                game.check_inventory_trigger();
                asked.lock().unwrap().clear();
                changed.lock().unwrap().clear();

                // A full stack is no oversize stack; nothing is asked.
                game.inventory[1] = Some(ItemStack::new("minecraft:stone", 64));
                game.check_inventory_trigger();
                assert!(asked.lock().unwrap().is_empty());
                assert!(game.inventory[1].is_some());

                // Over its item's maximum the mod is asked, in the slot's inventory numbering;
                // a refusal empties that slot only.
                changed.lock().unwrap().clear();
                game.inventory[2] = Some(ItemStack::new("minecraft:stone", 200));
                game.inventory[3] = Some(ItemStack::new("minecraft:diamond", 90));
                game.armor[0] = Some(ItemStack::new("minecraft:stone", 5));
                game.check_inventory_trigger();
                assert_eq!(
                    *asked.lock().unwrap(),
                    [
                        (2, "minecraft:stone".to_owned(), 200, 64),
                        (3, "minecraft:diamond".to_owned(), 90, 64),
                    ]
                );
                assert!(game.inventory[2].is_none(), "the refused stack is gone");
                assert!(game.inventory[3].is_some(), "an allowed one stays");
                assert!(game.inventory[1].is_some());
                // `player_inventory_changed` already hears the slots without it, once.
                let heard = changed.lock().unwrap().clone();
                assert_eq!(heard.len(), 1);
                assert!(!heard[0][2] && heard[0][3] && heard[0][39]);
                game.check_inventory_trigger();
                assert_eq!(changed.lock().unwrap().len(), 1);
            },
        );
        // No mod: nothing is removed, however large the stack.
        mod_platform::testing::with_mods(Vec::new().into(), || {
            game.inventory[5] = Some(ItemStack::new("minecraft:stone", 500));
            game.check_inventory_trigger();
            assert!(game.inventory[5].is_some());
        });
    });
}
