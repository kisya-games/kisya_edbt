//! [`OneOfNode`] and its structures.

use bevy::prelude::*;
use rand::{distributions::WeightedIndex, prelude::*, rngs::StdRng, seq::IteratorRandom};

use crate::core::{
    node::{BehaviourNode, CompositeNodeInfo, NodeRef},
    registrar::BehaviourNodeRegistrarAppExt,
    spawn::SpawnTaskExt,
    task::{ChildTaskFinished, TaskInserted, TaskStatus},
};

/// Plugin for [`OneOfNode`].
pub struct OneOfNodePlugin;

impl Plugin for OneOfNodePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OneOfNodeRng>();
        app.add_behaviour_node::<OneOfNode>()
            .with_setup_observer(on_one_of_setup_hook)
            .with_child_finish_observer(on_one_of_child_task_finished_hook)
            .register();
    }
}

/// Source of randomness for [`OneOfNode`]. Replace it with a seeded one for
/// deterministic runs.
#[derive(Resource)]
pub struct OneOfNodeRng(pub StdRng);

impl Default for OneOfNodeRng {
    fn default() -> Self { Self(StdRng::from_entropy()) }
}

impl OneOfNodeRng {
    /// Create a generator that always produces the same choices for `seed`.
    pub fn seeded(seed: u64) -> Self { Self(StdRng::seed_from_u64(seed)) }
}

/// Policy to run [`OneOfNode`].
#[derive(Debug, Default, Reflect, Clone)]
pub enum OneOfPolicy {
    /// Select a child randomly.
    #[default]
    Random,
    /// Select a child randomly with a weighted distribution.
    WeightedRandom(Vec<f32>),
}

/// Node that will randomly choose and run only one of its children.
///
/// **Note**: `OneOfNode` simply uses [rand](https://github.com/rust-random/rand) to choose
/// one of its children to run.
#[derive(Debug, Default, Reflect, Clone)]
pub struct OneOfNode {
    /// Policy used to determine what child to run.
    pub policy: OneOfPolicy,
}

impl BehaviourNode for OneOfNode {
    type Info<'a> = CompositeNodeInfo<'a>;
    type Task = ();

    fn build_task(&self) -> Self::Task { Self::Task::default() }
}

impl OneOfNode {
    /// Create a node with a [`OneOfPolicy::WeightedRandom`] policy.
    pub fn weighted(weights: Vec<f32>) -> Self {
        Self { policy: OneOfPolicy::WeightedRandom(weights) }
    }

    /// Create a node with a [`OneOfPolicy::Random`] policy.
    pub fn random() -> Self { Self { policy: OneOfPolicy::Random } }
}

fn on_one_of_setup_hook(
    event: On<TaskInserted<OneOfNode>>,
    mut cmd: Commands,
    mut rng: ResMut<OneOfNodeRng>,
    q_task: Query<NodeRef<OneOfNode>>,
) {
    let Ok(node) = q_task.get(event.entity) else {
        return;
    };

    let rng = &mut rng.0;
    let node_id = match node.policy {
        OneOfPolicy::Random => node.info().iter().choose(rng),
        OneOfPolicy::WeightedRandom(ref weights) => WeightedIndex::new(weights)
            .ok()
            .and_then(|dist| node.info().iter().nth(dist.sample(rng))),
    };

    if let Some(node_id) = node_id {
        cmd.entity(event.entity).spawn_task(node_id);
    } else {
        cmd.entity(event.entity).insert(TaskStatus::Success);
    }
}

fn on_one_of_child_task_finished_hook(event: On<ChildTaskFinished<OneOfNode>>, mut cmd: Commands) {
    cmd.entity(event.task).insert(event.child_status);
}
