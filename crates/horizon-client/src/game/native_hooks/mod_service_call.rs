use super::*;
use std::cell::Cell;

/// Most nested service calls (a provider calling another service): a cycle is refused, not run.
const MAX_SERVICE_DEPTH: u32 = 8;
/// Largest payload or reply, in bytes.
const MAX_SERVICE_BYTES: usize = 1 << 20;

thread_local! {
    static SERVICE_DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// The hook point. Does nothing in Horizon but ask the provider mod.
impl Game<'_> {
    /// A mod called service `service` of mod `provider`; only `provider` hears it, and answers
    /// with `reply` (empty: the service is not one it provides).
    pub(in crate::game) fn native_mod_service_call(
        &mut self,
        provider: &str,
        service: &str,
        payload: &mod_api::PayloadBytes,
        reply: &mut Option<Answered<mod_api::PayloadBytes>>,
    ) {
        self.fire_mod_service_call(provider, service, payload, reply);
    }

    /// `Commands::call_mod_service`: the provider is the service name's namespace. Refused for a
    /// name with no namespace or an empty path, for a provider that is not loaded, for a service
    /// the provider does not answer, for nesting past `MAX_SERVICE_DEPTH` and for bytes over
    /// `MAX_SERVICE_BYTES`.
    pub(in crate::game) fn native_call_mod_service(
        &mut self,
        name: &str,
        payload: &[u8],
    ) -> Result<Vec<u8>, mod_api::ModServiceError> {
        use mod_api::ModServiceError as E;
        let (provider, path) = name.split_once(':').ok_or(E::BadName)?;
        if provider.is_empty() || path.is_empty() {
            return Err(E::BadName);
        }
        if payload.len() > MAX_SERVICE_BYTES {
            return Err(E::TooLarge);
        }
        if mod_api::__private::loaded_mods().get(provider).is_none() {
            return Err(E::ProviderNotLoaded);
        }
        let depth = SERVICE_DEPTH.get();
        if depth >= MAX_SERVICE_DEPTH {
            return Err(E::TooDeep);
        }
        SERVICE_DEPTH.set(depth + 1);
        let mut reply = None;
        self.native_mod_service_call(
            provider,
            name,
            &mod_api::PayloadBytes(payload.to_vec()),
            &mut reply,
        );
        SERVICE_DEPTH.set(depth);
        match reply {
            Some(answered) if answered.answer.0.len() > MAX_SERVICE_BYTES => Err(E::TooLarge),
            Some(answered) => Ok(answered.answer.0),
            None => Err(E::Unhandled),
        }
    }
}
