//! The `permission_group_write` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0641

pub trait Hooks {
    /// A mod asked `permission_group_add` or `permission_group_remove` to change the groups of
    /// the player `uuid`. Only the mod `provider`, which provided the selected permission handler
    /// `handler` (through `permission_gather_handler`), is asked: no other mod is called, so no
    /// other mod can answer for the group list or sees which player and group it concerns.
    /// `add` is true to put the player in `group`, false to take them out; `online` is the
    /// player's UUID when they are on this server and `None` when they are not. Answer `true`
    /// once the provider applied the change (and publish the new groups with
    /// `permission_set_groups`), `false` when it refuses; the host call returns that answer. An
    /// answer from a mod other than the provider and no answer are `false`: nothing is written
    /// for a refusal. A group write the provider asks again from inside its answer is refused
    /// with `Recursive`. Side: server.
    #[hook(
        side = "server",
        contract = "replace",
        out = "answer",
        answered_by = "mod",
        owner = "provider",
        neoforge = "none (no NeoForge counterpart; permission groups are a Horizon service)"
    )]
    fn permission_group_write(
        handler: &str,
        provider: &str,
        online: Option<u128>,
        uuid: u128,
        group: &str,
        add: bool,
        answer: &mut Option<mod_api::Answered<bool>>,
    );
}
