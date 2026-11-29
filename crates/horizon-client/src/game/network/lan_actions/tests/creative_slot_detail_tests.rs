//! `creative_slot_detail` tells the whole stack a creative player sets, unless a mod refused.
use horizon_client::items::ItemStack;
use mod_api::{CreativeSlotDetailEvent, CreativeSlotEvent, Flow, Hooks, ModEntry, ServerHost};
use std::sync::{Arc, Mutex};

struct Probe(Arc<Mutex<Vec<(String, i32, String, u32)>>>);
#[mod_api::__subscriptions]
impl Hooks for Probe {
    /// Refuses slot 40.
    fn creative_slot(&self, _: &mut dyn ServerHost, event: &mut CreativeSlotEvent<'_>) -> Flow {
        if event.slot == 40 {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn creative_slot_detail(
        &self,
        _: &mut dyn ServerHost,
        event: &mut CreativeSlotDetailEvent<'_>,
    ) {
        self.0.lock().unwrap().push((
            event.name.to_string(),
            event.slot,
            mod_api::__private::item_key_id(event.stack.item())
                .unwrap_or_default()
                .to_owned(),
            event.stack.count(),
        ));
    }
}

#[test]
#[ignore = "daily"]
fn a_creative_stack_is_told_whole_unless_refused() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mods: mod_api::Mods = vec![ModEntry::new(
        "creative-probe",
        Box::new(Probe(Arc::clone(&heard))),
    )]
    .into();
    mod_platform::testing::with_mods(mods, || {
        crate::game::native_guest_turn_tests::with_guests(|game| {
            let stack = ItemStack::new("minecraft:diamond_sword", 1);
            assert!(game.guest_may_set_creative_slot(13, 36, Some(&stack)));
            assert!(!game.guest_may_set_creative_slot(13, 40, Some(&stack)));
            assert!(game.guest_may_set_creative_slot(13, 37, None));
            assert_eq!(
                *heard.lock().unwrap(),
                [(
                    "guest13".to_owned(),
                    36,
                    "minecraft:diamond_sword".to_owned(),
                    1
                )]
            );
        });
    });
}
