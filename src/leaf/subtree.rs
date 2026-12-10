//! [`SubtreeNode`] and related structs.

use bevy::prelude::*;

use crate::{
    core::{
        node::{BehaviourNode, LeafNodeInfo, NodeRef, TreeNodeId},
        registrar::BehaviourNodeRegistrarAppExt,
        task::{ChildTaskFinished, TaskInserted, TaskStatus},
        tree::BehaviourTree,
    },
    prelude::SpawnTaskExt,
};

/// Plugin for [`SubtreeNode`].
pub struct SubtreeNodePlugin;

impl Plugin for SubtreeNodePlugin {
    fn build(&self, app: &mut App) {
        app.add_behaviour_node::<SubtreeNode>()
            .with_setup_observer(on_subtree_setup_hook)
            .with_child_finish_observer(on_subtree_child_task_finished_hook)
            .register();
    }
}

/// Node that will simply run a subtree root node as a child
/// of this node. It will be [`TaskStatus::Running`] until the child
/// node is done; and will return what child returns.
///
/// A subtree is a dependency of the tree asset that uses it: wait for
/// [`LoadedWithDependencies`] before running the tree.
///
/// Recursive subtrees are not supported for now: a tree that depends on itself,
/// directly or through other subtrees, never finishes loading.
///
/// [`LoadedWithDependencies`]: bevy::asset::AssetEvent::LoadedWithDependencies
#[derive(Debug, Default, Reflect, Clone)]
pub struct SubtreeNode {
    /// Source of a subtree to run.
    pub source: Handle<BehaviourTree>,
}

impl SubtreeNode {
    /// Create a new [`SubtreeNode`] from a tree handle.
    pub fn new(handle: Handle<BehaviourTree>) -> Self { Self { source: handle } }
}

impl BehaviourNode for SubtreeNode {
    type Info<'a> = LeafNodeInfo<'a>;
    type Task = ();

    fn build_task(&self) -> Self::Task { () }
}

fn on_subtree_setup_hook(
    event: On<TaskInserted<SubtreeNode>>,
    mut cmd: Commands,
    trees: Res<Assets<BehaviourTree>>,
    q_task: Query<NodeRef<SubtreeNode>>,
) {
    let Ok(node) = q_task.get(event.entity) else {
        return;
    };

    match trees.get(&node.source) {
        Some(tree) => {
            let tree_node_id = TreeNodeId { node: tree.get_root_id(), tree: node.source.id() };
            cmd.entity(event.entity).spawn_task(tree_node_id);
        },
        None => {
            error!("SubtreeNode tree is not loaded: {:?}", node.source);
            cmd.entity(event.entity).insert(TaskStatus::Failure);
        },
    }
}

fn on_subtree_child_task_finished_hook(
    event: On<ChildTaskFinished<SubtreeNode>>,
    mut cmd: Commands,
) {
    cmd.entity(event.task).insert(event.child_status);
}
