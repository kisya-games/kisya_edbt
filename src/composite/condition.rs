//! [`ConditionNode`] and its structures.

use bevy::prelude::*;
use kisya_edbt_derive::BehaviourNode;

use crate::core::{
    node::NodeRef,
    query::TaskMut,
    registrar::BehaviourNodeRegistrarAppExt,
    spawn::SpawnTaskExt,
    task::{ChildTaskFinished, TaskStarted, TaskStatus},
};

/// Plugin for [`ConditionNode`] and [`ConditionTask`].
pub struct ConditionNodePlugin;

impl Plugin for ConditionNodePlugin {
    fn build(&self, app: &mut App) {
        app.add_behaviour_node::<ConditionNode>()
            .with_setup_observer(on_condition_setup_hook)
            .with_child_finish_observer(on_condition_child_task_finished_hook)
            .register();
    }
}

/// Node with a conditional rule to run one of two branches.
///
/// *ConditionNode* works as `if` construction with 2 or 3 children:
/// - The first child is a condition, depending on result of which it will
///   decide what to do next.
/// - If condition child returned [`TaskStatus::Success`], then run the second
///   child (true branch) and return its status.
/// - If condition child returned [`TaskStatus::Failure`], then run the third
///   child (optional else branch) and return its status, or return
///   [`TaskStatus::Failure`] if there is none.
#[derive(Debug, Default, Reflect, Clone, Copy, BehaviourNode)]
#[behaviour_node(
    info = slots(condition(name = "If"), then_branch, else_branch(optional)),
    task = ConditionTask,
)]
pub struct ConditionNode;

/// Task for [`ConditionNode`].
#[derive(Default, Reflect)]
pub struct ConditionTask {
    was_condition_run: bool,
}

fn on_condition_setup_hook(
    event: On<TaskStarted<ConditionNode>>,
    mut cmd: Commands,
    q_task: Query<NodeRef<ConditionNode>>,
) {
    let Ok(node) = q_task.get(event.task) else {
        return;
    };

    match node.info().condition() {
        Some(node_id) => {
            cmd.entity(event.task).spawn_task(node_id);
        },
        None => {
            cmd.entity(event.task).insert(TaskStatus::Success);
        },
    };
}

fn on_condition_child_task_finished_hook(
    event: On<ChildTaskFinished<ConditionNode>>,
    mut cmd: Commands,
    mut q_task: Query<(TaskMut<ConditionNode>, NodeRef<ConditionNode>)>,
) {
    let Ok((mut task, node)) = q_task.get_mut(event.task) else {
        return;
    };

    match (event.child_status, task.was_condition_run) {
        (condition_status @ (TaskStatus::Success | TaskStatus::Failure), false) => {
            let info = node.info();
            let branch = if condition_status == TaskStatus::Success {
                info.then_branch()
            } else {
                info.else_branch()
            };

            if let Some(node_id) = branch {
                cmd.entity(event.task).spawn_task(node_id);
            } else {
                cmd.entity(event.task).insert(condition_status);
            }
            task.was_condition_run = true;
        },
        (child_status @ (TaskStatus::Success | TaskStatus::Failure), true) => {
            cmd.entity(event.task).insert(child_status);
        },
        _ => {
            error!("Unexpected state of ConditionNode");
        },
    };
}
