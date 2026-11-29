mod api {
    #[derive(Clone, Debug, PartialEq)]
    pub struct PayloadBytes(pub Vec<u8>);
}
#[test]
fn only_the_named_provider_is_asked_and_its_answer_names_it() {
    struct Echo(&'static str);
    #[mod_api::__subscriptions]
    impl Hooks for Echo {
        fn mod_service_call(
            &self,
            _: &mut dyn ServerHost,
            event: &mut ModServiceCallEvent<'_>,
        ) -> Option<generated::mod_api::PayloadBytes> {
            // Each mod answers every name it hears, so a reply proves who was asked.
            let mut bytes = event.payload.0.clone();
            bytes.extend_from_slice(self.0.as_bytes());
            Some(generated::mod_api::PayloadBytes(bytes))
        }
    }
    struct Quiet;
    #[mod_api::__subscriptions]
    impl Hooks for Quiet {
        fn mod_service_call(
            &self,
            _: &mut dyn ServerHost,
            _: &mut ModServiceCallEvent<'_>,
        ) -> Option<generated::mod_api::PayloadBytes> {
            None
        }
    }
    install(
        vec![
            ModEntry::new("first", Box::new(Echo("first"))),
            ModEntry::new("quiet", Box::new(Quiet)),
            ModEntry::new("second", Box::new(Echo("second"))),
        ]
        .into(),
    );
    let payload = generated::mod_api::PayloadBytes(b"a".to_vec());
    let mut reply = None;
    dispatch_mod_service_call(&mut TestHost, "second", "second:act", &payload, &mut reply);
    assert_eq!(
        reply,
        Some(Answered {
            answer: generated::mod_api::PayloadBytes(b"asecond".to_vec()),
            mod_id: "second"
        })
    );
    // A provider that answers nothing leaves the reply empty; an absent one is never asked.
    let mut reply = None;
    dispatch_mod_service_call(&mut TestHost, "quiet", "quiet:act", &payload, &mut reply);
    assert_eq!(reply, None);
    dispatch_mod_service_call(&mut TestHost, "absent", "absent:act", &payload, &mut reply);
    assert_eq!(reply, None);
}
