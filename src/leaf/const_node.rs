//! [`ConstNode`] and related structs.

use bevy::prelude::*;
use kisya_edbt_derive::BehaviourNode;

use crate::core::{
    node::NodeRef,
    registrar::BehaviourNodeRegistrarAppExt,
    task::{TaskStarted, TaskStatus},
};

/// Plugin for [`ConstNode`].
pub struct ConstNodePlugin;

impl Plugin for ConstNodePlugin {
    fn build(&self, app: &mut App) {
        app.add_behaviour_node::<ConstNode>().with_setup_observer(on_const_setup_hook).register();
    }
}

/// Node that finishes immediately with a fixed status and no side effects.
#[derive(Debug, Reflect, Clone, Copy, BehaviourNode)]
#[behaviour_node(info = leaf, task = ())]
pub struct ConstNode {
    /// Status this node finishes with.
    pub status: TaskStatus,
}

impl Default for ConstNode {
    fn default() -> Self { Self::success() }
}

impl ConstNode {
    /// Create a node that immediately succeeds.
    pub fn success() -> Self { Self { status: TaskStatus::Success } }

    /// Create a node that immediately fails.
    pub fn failure() -> Self { Self { status: TaskStatus::Failure } }
}

fn on_const_setup_hook(
    event: On<TaskStarted<ConstNode>>,
    mut cmd: Commands,
    q_task: Query<NodeRef<ConstNode>>,
) {
    let Ok(node) = q_task.get(event.task) else {
        return;
    };
    cmd.entity(event.task).insert(node.status);
}
