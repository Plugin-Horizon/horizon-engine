//! Permission nodes for server mods: gathering them and the handler when a server starts, the
//! host's query with its recursion guard, and dropping the service when the server closes.

use super::Game;
use super::handler::gather_handlers;
use super::permission_service::{
    Gathered, LevelSource, ModAnswer, ModAnswers, PermissionService,
};
use mod_api::{
    MAX_SNAPSHOT_NODES, NodeDefault, PermissionContext, PermissionError, PermissionGroups,
    PermissionLevel, PermissionNode, PermissionNodes, PermissionSnapshot, PermissionSnapshotEntry,
    PermissionValue, PermissionValueType, TriState, check_contexts, check_groups,
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

/// The live operator level (0 to 4) of each online player the game is asking about, by UUID. The
/// built-in handler reads it before the operator list: a dedicated server's level is in that list,
/// an integrated or LAN server has none, and its players' levels exist only on the player.
type LiveLevels = Arc<Mutex<HashMap<u128, u8>>>;

/// Whether a query is being answered, so one asked again meanwhile is refused as recursive.
/// Side: server.
#[derive(Default)]
pub(crate) struct QueryState {
    active: bool,
    tripped: bool,
    live_levels: LiveLevels,
    /// The groups a permission provider published, by player UUID; dropped with the server.
    groups: HashMap<u128, PermissionGroups>,
    /// Whether a group write is being answered by the provider.
    writing: bool,
}

/// The most players the groups of which are held at once.
const MAX_GROUP_PLAYERS: usize = 65536;

impl QueryState {
    /// The groups published for `uuid`; none when no provider published any.
    pub(crate) fn groups_of(&self, uuid: u128) -> PermissionGroups {
        self.groups.get(&uuid).cloned().unwrap_or_default()
    }

    /// Stores the groups published for `uuid` (an empty value takes them back) and returns the
    /// ones they replace when the stored value changed, `None` when it did not. Refused with
    /// `InvalidInput` for a bad name or count, or for a new player past the limit; nothing is
    /// written then. Side: server.
    pub(crate) fn set_groups(
        &mut self,
        uuid: u128,
        groups: PermissionGroups,
    ) -> Result<Option<PermissionGroups>, PermissionError> {
        check_groups(&groups)?;
        let old = self.groups_of(uuid);
        if old == groups {
            return Ok(None);
        }
        if groups == PermissionGroups::default() {
            self.groups.remove(&uuid);
        } else {
            if !self.groups.contains_key(&uuid) && self.groups.len() >= MAX_GROUP_PLAYERS {
                return Err(PermissionError::InvalidInput);
            }
            self.groups.insert(uuid, groups);
        }
        Ok(Some(old))
    }

    /// Starts a group write. Refused with `Recursive` while another is being answered or a node
    /// query is, so a provider that asks again from inside its answer changes nothing.
    pub(super) fn enter_write(&mut self) -> Result<(), PermissionError> {
        if self.active || self.writing {
            return Err(PermissionError::Recursive);
        }
        self.writing = true;
        Ok(())
    }

    /// Ends the group write `enter_write` started.
    pub(super) fn leave_write(&mut self) {
        self.writing = false;
    }

    /// Starts a query. Refused with `Recursive` while another is being answered, and the
    /// enclosing query is then refused too when it ends (`leave`).
    pub(super) fn enter(&mut self) -> Result<(), PermissionError> {
        if self.active {
            self.tripped = true;
            return Err(PermissionError::Recursive);
        }
        self.active = true;
        Ok(())
    }

    /// Whether a query is being answered, so the service is out of the host for its handler.
    pub(crate) fn is_active(&self) -> bool {
        self.active
    }

    /// Ends the query `enter` started; a query asked again while it was answered fails it too.
    fn leave<T>(&mut self, result: Result<T, PermissionError>) -> Result<T, PermissionError> {
        self.active = false;
        if std::mem::take(&mut self.tripped) {
            return Err(PermissionError::Recursive);
        }
        result
    }

    /// The built-in handler's operator levels: an online player's live level first, then
    /// `listed` (the dedicated server's operator list by UUID), else level 0. An integrated or LAN
    /// server has no list, so its players' levels exist only as their live level.
    pub(crate) fn level_source(
        &self,
        listed: impl Fn(u128) -> Option<i32> + Send + Sync + 'static,
    ) -> LevelSource {
        let live = Arc::clone(&self.live_levels);
        Arc::new(move |online, uuid| {
            let live_level = online
                .and_then(|_| live.lock().ok())
                .and_then(|levels| levels.get(&uuid).copied())
                .map(i32::from);
            live_level
                .or_else(|| listed(uuid))
                .map_or(PermissionLevel::All, PermissionLevel::from_level)
        })
    }

    fn set_live_level(&self, uuid: u128, level: Option<u8>) {
        if let Ok(mut levels) = self.live_levels.lock() {
            match level {
                Some(level) => levels.insert(uuid, level),
                None => levels.remove(&uuid),
            };
        }
    }
}

/// What a query needs of the game: its service and guard, who is online, and the mods' answers.
/// The game implements it; the tests do with a fake that can ask again from inside an answer.
pub(crate) trait PermissionHost: ModAnswers {
    /// The service and the guard of the open server.
    fn permission_parts(&mut self) -> (&mut PermissionService, &mut QueryState);

    /// The live operator level of `uuid`, or `None` when the player is not on this server.
    fn online_level(&self, uuid: u128) -> Option<u8>;
}

/// Answers `node` for `uuid` through the server's selected handler. `online` is `uuid` when the
/// player is on this server. The service is taken out of the host while it answers, because a mod
/// handler is handed the host: a query it asks again finds the guard set and fails with
/// `Recursive`, and so does the enclosing query. Side: server.
pub(crate) fn run_query<H: PermissionHost>(
    host: &mut H,
    node: &PermissionNode,
    uuid: u128,
    contexts: &[PermissionContext],
) -> Result<PermissionValue, PermissionError> {
    let level = host.online_level(uuid);
    let (service, state) = host.permission_parts();
    state.enter()?;
    state.set_live_level(uuid, level);
    let mut taken = std::mem::take(service);
    let result = taken.query_with(node, level.map(|_| uuid), uuid, contexts, host);
    let (service, state) = host.permission_parts();
    *service = taken;
    state.leave(result)
}

/// Declares `node` after gathering, for the server's one service. Refused with `Recursive` while a
/// query is being answered (the handler that is asked holds the service); the service's own
/// refusals otherwise (`declare_late`). Side: server.
pub(crate) fn run_declare<H: PermissionHost>(
    host: &mut H,
    node: &PermissionNode,
    default: &NodeDefault,
) -> Result<(), PermissionError> {
    let (service, state) = host.permission_parts();
    if state.is_active() {
        return Err(PermissionError::Recursive);
    }
    service.declare_late(node.clone(), default.clone())
}

/// The names of the declared Boolean nodes under `prefix` that the handler answers `true` for
/// `uuid`, in name order, stopping after `limit` of them. Every matching node is a query of its
/// own; the first failure is the result, never a partial list. Refused with `Recursive` while a
/// query is being answered. Side: server.
pub(crate) fn run_nodes_with_prefix<H: PermissionHost>(
    host: &mut H,
    prefix: &str,
    uuid: u128,
    contexts: &[PermissionContext],
    limit: usize,
) -> Result<Vec<String>, PermissionError> {
    let (service, state) = host.permission_parts();
    if state.is_active() {
        return Err(PermissionError::Recursive);
    }
    let nodes = service.boolean_nodes_with_prefix(prefix)?;
    let mut granted = Vec::new();
    for node in nodes {
        if granted.len() >= limit {
            break;
        }
        match run_query(host, &node, uuid, contexts)? {
            PermissionValue::Boolean(true) => granted.push(node.name),
            PermissionValue::Boolean(false) => {}
            _ => return Err(PermissionError::WrongType),
        }
    }
    Ok(granted)
}

/// One player's answers to `nodes` as plain data: each distinct node is one query of its own, in
/// the order given, and a refused query is kept in its entry. Refused as a whole with `Recursive`
/// while a query is being answered, `InvalidInput` for more than [`MAX_SNAPSHOT_NODES`] nodes or
/// bad contexts, and `NotInitialized` before gathering. Side: server.
pub(crate) fn run_snapshot<H: PermissionHost>(
    host: &mut H,
    uuid: u128,
    nodes: &[PermissionNode],
    contexts: &[PermissionContext],
) -> Result<PermissionSnapshot, PermissionError> {
    let (service, state) = host.permission_parts();
    if state.is_active() {
        return Err(PermissionError::Recursive);
    }
    if !service.is_initialized() {
        return Err(PermissionError::NotInitialized);
    }
    if nodes.len() > MAX_SNAPSHOT_NODES {
        return Err(PermissionError::InvalidInput);
    }
    check_contexts(contexts)?;
    let mut entries: Vec<PermissionSnapshotEntry> = Vec::with_capacity(nodes.len());
    for node in nodes {
        if entries.iter().any(|entry| entry.node == *node) {
            continue;
        }
        let answer = run_query(host, node, uuid, contexts);
        entries.push(PermissionSnapshotEntry {
            node: node.clone(),
            answer,
        });
    }
    Ok(PermissionSnapshot { uuid, entries })
}

/// Grants the Boolean node `node` to `uuid` for `source`. Refused with `Recursive` while a query
/// is being answered (the service is out of the host then), else as `PermissionService::grant`.
/// Side: server.
pub(crate) fn run_grant<H: PermissionHost>(
    host: &mut H,
    uuid: u128,
    node: &PermissionNode,
    source: &str,
) -> Result<(), PermissionError> {
    let (service, state) = host.permission_parts();
    if state.is_active() {
        return Err(PermissionError::Recursive);
    }
    service.grant(uuid, node, source)
}

/// Takes back every grant `source` made to `uuid`; the number taken back. Side: server.
pub(crate) fn run_revoke<H: PermissionHost>(
    host: &mut H,
    uuid: u128,
    source: &str,
) -> Result<u32, PermissionError> {
    let (service, state) = host.permission_parts();
    if state.is_active() {
        return Err(PermissionError::Recursive);
    }
    service.revoke(uuid, source)
}

/// `run_query` for a Boolean node. Refused with `WrongType` for any other node, before any handler
/// runs. Side: server.
pub(crate) fn run_query_bool<H: PermissionHost>(
    host: &mut H,
    node: &PermissionNode,
    uuid: u128,
) -> Result<bool, PermissionError> {
    if node.value_type != PermissionValueType::Boolean {
        return Err(PermissionError::WrongType);
    }
    match run_query(host, node, uuid, &[])? {
        PermissionValue::Boolean(answer) => Ok(answer),
        _ => Err(PermissionError::WrongType),
    }
}

/// Tells an explicit decision from "no policy decided" for a Boolean node: the handler's answer
/// against what the node's default alone gives `uuid`. A different answer is `True` or `False`;
/// the same answer changes nothing and is `Default`. Refused with `WrongType` for a node that is
/// not Boolean, before any handler runs. Side: server.
pub(crate) fn run_query_tristate<H: PermissionHost>(
    host: &mut H,
    node: &PermissionNode,
    uuid: u128,
    contexts: &[PermissionContext],
) -> Result<TriState, PermissionError> {
    let answer = run_query_bool_with(host, node, uuid, contexts)?;
    let online = host.online_level(uuid).map(|_| uuid);
    let default = host
        .permission_parts()
        .0
        .default_answer(node, online, uuid)?;
    Ok(match (answer == default, answer) {
        (true, _) => TriState::Default,
        (false, true) => TriState::True,
        (false, false) => TriState::False,
    })
}

/// `run_query_bool` with contexts. Side: server.
fn run_query_bool_with<H: PermissionHost>(
    host: &mut H,
    node: &PermissionNode,
    uuid: u128,
    contexts: &[PermissionContext],
) -> Result<bool, PermissionError> {
    if node.value_type != PermissionValueType::Boolean {
        return Err(PermissionError::WrongType);
    }
    match run_query(host, node, uuid, contexts)? {
        PermissionValue::Boolean(answer) => Ok(answer),
        _ => Err(PermissionError::WrongType),
    }
}

/// The collector the mods' `permission_gather_nodes` fills. It declares into the service, naming
/// the mod that declares (`current_native_mod`). A node declared again identically is accepted with
/// a warning; a conflicting one is refused for that node alone. No declaration fails the gather.
struct NodeCollector {
    service: PermissionService,
}

impl NodeCollector {
    fn declare(
        &mut self,
        node: PermissionNode,
        default: NodeDefault,
        children: &[PermissionNode],
    ) -> Result<(), PermissionError> {
        let owner = mod_api::content::crash::current_native_mod().unwrap_or("an unknown mod");
        let name = node.name.clone();
        match self.service.gather_node(owner, node, default, children)? {
            Gathered::Registered => Ok(()),
            Gathered::Identical { first } => {
                log::warn!(
                    "permission node \"{name}\" is declared by {first} and again by {owner} with the same type, default and children: accepted once"
                );
                Ok(())
            }
            Gathered::Conflict { first } => {
                log::error!(
                    "permission node \"{name}\" is declared by {first} and by {owner} with a different default or children: the declaration by {owner} is refused, {first}'s stands"
                );
                Err(PermissionError::DuplicateNode)
            }
        }
    }
}

impl PermissionNodes for NodeCollector {
    fn add(&mut self, node: PermissionNode, default: NodeDefault) -> Result<(), PermissionError> {
        self.declare(node, default, &[])
    }

    fn add_with_children(
        &mut self,
        node: PermissionNode,
        default: NodeDefault,
        children: &[PermissionNode],
    ) -> Result<(), PermissionError> {
        if node.value_type != PermissionValueType::Boolean {
            return Err(PermissionError::WrongType);
        }
        self.declare(node, default, children)
    }
}

/// Runs `gather` (the mods' hook) over `service` and returns the service with the declared
/// nodes. A refused declaration is refused alone; the gather itself never fails. Side: server.
pub(super) fn gathered_nodes(
    service: PermissionService,
    gather: impl FnOnce(&mut dyn PermissionNodes),
) -> PermissionService {
    let mut collector = NodeCollector { service };
    gather(&mut collector);
    collector.service
}

impl ModAnswers for Game<'_> {
    fn answer(
        &mut self,
        handler: &str,
        provider: &str,
        node: &PermissionNode,
        default: &NodeDefault,
        online: Option<u128>,
        uuid: u128,
        contexts: &[PermissionContext],
    ) -> Option<ModAnswer> {
        let mut answer = None;
        self.native_permission_handler_query(mod_api::__private::PermissionHandlerQueryCall {
            handler,
            provider,
            node,
            default,
            online,
            uuid,
            contexts,
            answer: &mut answer,
        });
        answer.map(|answered| ModAnswer {
            mod_id: answered.mod_id.to_owned(),
            answer: answered.answer,
        })
    }
}

impl PermissionHost for Game<'_> {
    fn permission_parts(&mut self) -> (&mut PermissionService, &mut QueryState) {
        (
            &mut self.permission_service,
            &mut self.permission_query_state,
        )
    }

    /// A guest still joining counts: its first command tree is decided while it is not placed yet,
    /// and must see the same online state as the command it runs right after.
    fn online_level(&self, uuid: u128) -> Option<u8> {
        self.lan.as_ref().and_then(|host| {
            host.hub
                .guests
                .iter()
                .find(|guest| guest.uuid == uuid && guest.participates_online())
                .map(|guest| guest.permission)
        })
    }
}

impl Game<'_> {
    /// Gathers this server's permission nodes and handlers and selects the handler
    /// `configured_handler` names (`permission-handler`; empty selects the built-in one). Asked
    /// once per server start, after the operator list is read and before `server_starting`. The
    /// built-in handler reads an online player's live operator level, else the operator list by
    /// UUID. Side: server.
    pub(super) fn gather_permission_nodes(&mut self, configured_handler: &str) {
        let lists = self.server_lists.clone();
        let levels = self.permission_query_state.level_source(move |uuid| {
            let lists = lists.as_ref()?.lock().ok()?;
            lists
                .ops
                .entries()
                .into_iter()
                .find(|entry| entry.user.id == uuid)
                .map(|entry| entry.level)
        });
        let mut service = PermissionService::new();
        service.set_level_source(levels);
        let mut service = gathered_nodes(service, Self::native_permission_gather_nodes);
        let mut handlers = Vec::new();
        self.native_permission_gather_handler(&mut handlers);
        let gathered: Vec<(&str, &str)> = handlers
            .iter()
            .map(|handler| (handler.answer.as_str(), handler.mod_id))
            .collect();
        if let Err(error) = gather_handlers(&mut service, &gathered, configured_handler) {
            log::error!(
                "permission handlers were not gathered ({error}): no permission query is answered and command usages with a permission node are refused"
            );
        }
        self.permission_service = service;
    }

    /// Drops this server's permission service when the server closes; a reopened server gathers
    /// afresh. Side: server.
    pub(super) fn reset_permission_service(&mut self) {
        self.permission_service = PermissionService::new();
        self.permission_query_state = QueryState::default();
    }

    /// Answers `node` for `uuid` through this server's selected handler. Online and offline UUIDs
    /// are answered. Side: server.
    pub(super) fn permission_query(
        &mut self,
        node: &PermissionNode,
        uuid: u128,
        contexts: &[PermissionContext],
    ) -> Result<PermissionValue, PermissionError> {
        run_query(self, node, uuid, contexts)
    }

    /// Declares `node` after the server started, as `permission_declare_node` asks. Side: server.
    pub(super) fn permission_declare_node(
        &mut self,
        node: &PermissionNode,
        default: &NodeDefault,
    ) -> Result<(), PermissionError> {
        run_declare(self, node, default)
    }

    /// The Boolean nodes under `prefix` granted to `uuid`. Side: server.
    pub(super) fn permission_nodes_with_prefix(
        &mut self,
        prefix: &str,
        uuid: u128,
        contexts: &[PermissionContext],
    ) -> Result<Vec<String>, PermissionError> {
        run_nodes_with_prefix(self, prefix, uuid, contexts, usize::MAX)
    }

    /// Whether any Boolean node under `prefix` is granted to `uuid`. Side: server.
    pub(super) fn permission_query_prefix(
        &mut self,
        prefix: &str,
        uuid: u128,
        contexts: &[PermissionContext],
    ) -> Result<bool, PermissionError> {
        run_nodes_with_prefix(self, prefix, uuid, contexts, 1).map(|granted| !granted.is_empty())
    }

    /// One player's answers to `nodes` as plain data. Side: server.
    pub(super) fn permission_snapshot(
        &mut self,
        uuid: u128,
        nodes: &[PermissionNode],
        contexts: &[PermissionContext],
    ) -> Result<PermissionSnapshot, PermissionError> {
        run_snapshot(self, uuid, nodes, contexts)
    }

    /// `permission_query_tristate`: an explicit decision, or none. Side: server.
    pub(super) fn permission_query_tristate(
        &mut self,
        node: &PermissionNode,
        uuid: u128,
        contexts: &[PermissionContext],
    ) -> Result<TriState, PermissionError> {
        run_query_tristate(self, node, uuid, contexts)
    }

    /// Grants a Boolean node to a player for a source. Side: server.
    pub(super) fn permission_grant(
        &mut self,
        uuid: u128,
        node: &PermissionNode,
        source: &str,
    ) -> Result<(), PermissionError> {
        run_grant(self, uuid, node, source)
    }

    /// Takes back a source's grants for a player. Side: server.
    pub(super) fn permission_revoke(
        &mut self,
        uuid: u128,
        source: &str,
    ) -> Result<u32, PermissionError> {
        run_revoke(self, uuid, source)
    }

    /// See `permission_group_write`. Side: server.
    pub(super) fn permission_group_add(
        &mut self,
        uuid: u128,
        group: &str,
    ) -> Result<bool, PermissionError> {
        self.permission_group_write(uuid, group, true)
    }

    /// See `permission_group_write`. Side: server.
    pub(super) fn permission_group_remove(
        &mut self,
        uuid: u128,
        group: &str,
    ) -> Result<bool, PermissionError> {
        self.permission_group_write(uuid, group, false)
    }

    /// The groups a provider published for `uuid`. Side: server.
    pub(super) fn permission_groups(&self, uuid: u128) -> PermissionGroups {
        self.permission_query_state.groups_of(uuid)
    }

    /// A provider publishes `uuid`'s groups; `permission_groups_changed` is fired once when the
    /// stored value changed. Whether it changed. Side: server.
    pub(super) fn permission_set_groups(
        &mut self,
        uuid: u128,
        groups: &PermissionGroups,
    ) -> Result<bool, PermissionError> {
        let Some(old) = self
            .permission_query_state
            .set_groups(uuid, groups.clone())?
        else {
            return Ok(false);
        };
        let entity = self.lan.as_ref().and_then(|lan| {
            lan.hub
                .guests
                .iter()
                .find(|g| g.participates_online() && g.uuid == uuid)
                .map(|g| g.entity_id)
        });
        self.native_permission_groups_changed(uuid, entity, &old, groups);
        Ok(true)
    }

    /// `permission_group_add` and `permission_group_remove`: asks the mod that provides the
    /// selected permission handler, and only it, to change `uuid`'s membership of `group`.
    /// Whether it applied the change; false for a refusal, no provider and no answer. Side: server.
    pub(super) fn permission_group_write(
        &mut self,
        uuid: u128,
        group: &str,
        add: bool,
    ) -> Result<bool, PermissionError> {
        if group.is_empty() || group.len() > mod_api::MAX_GROUP_NAME_LEN {
            return Err(PermissionError::InvalidInput);
        }
        self.permission_query_state.enter_write()?;
        let provider = self
            .permission_service
            .provider()
            .map(|(handler, owner)| (handler.to_owned(), owner.to_owned()));
        let applied = match provider {
            None => false,
            Some((handler, provider)) => {
                let online = self.lan.as_ref().and_then(|lan| {
                    lan.hub
                        .guests
                        .iter()
                        .any(|g| g.participates_online() && g.uuid == uuid)
                        .then_some(uuid)
                });
                let mut answer = None;
                self.native_permission_group_write(mod_api::__private::PermissionGroupWriteCall {
                    handler: &handler,
                    provider: &provider,
                    online,
                    uuid,
                    group,
                    add,
                    answer: &mut answer,
                });
                answer.is_some_and(|answered| answered.mod_id == provider && answered.answer)
            }
        };
        self.permission_query_state.leave_write();
        Ok(applied)
    }

    /// `permission_query` for a Boolean node. Side: server.
    pub(super) fn permission_query_bool(
        &mut self,
        node: &PermissionNode,
        uuid: u128,
    ) -> Result<bool, PermissionError> {
        run_query_bool(self, node, uuid)
    }
}
