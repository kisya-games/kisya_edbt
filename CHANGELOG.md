# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-10

### Added
- `TaskStarted<N>` event for setup hooks, triggered once when a task is spawned from its node.
- `BehaviourSystems` set to order systems around the behaviour runner.
- `CoreBehaviourPlugin::schedule` to run behaviours in a schedule other than `Update`.
- `OneOfNodeRng` resource, the source of randomness for `OneOfNode`. Insert
  `OneOfNodeRng::seeded` for deterministic runs.
- `#[derive(BehaviourNode)]` with `#[behaviour_node(info = ..., task = ...)]` to implement nodes
  without boilerplate. `info = slots(...)` describes node's children by name, generating an info
  with validation and accessors.

### Changed
- Bevy 0.20. Observers are now typed as `On<TaskStarted<N>>` instead of
  `On<TaskAdded, TaskWorker<N>>`, same for the other task events.
- `BehaviourRunnerCycles` now tracks spawned task entities and check them upon deciding
  whether or not to rerun a new cycle.
- `SleepingTask` is not an enum, which allows `TaskRef`/`TaskMut` `IS_ARCHETYPAL` to be `false`.
  This means that putting tasks to sleep and awaking them isn't an archetype change.
- General performance improvements of the behaviour runner: 40-65% faster updates of instant
  tasks and 45-96% faster updates of multiframe tasks.
- `SubtreeNode` loads its subtree as a dependency of the tree (no recursion for now).

### Fixed
- `Behaviour`, `DisabledBehaviour`, `TaskWorker`, `TaskStatus` and `TaskInfo` reflect
  `Component` and are registered.
- `SleepingTask` and `DisabledTask` reflect `Component`, `BehaviourRunnerCycles` reflects
  `Resource`. They are registered along with the task relationship components
  (`TaskOf`, `TaskPool`, `TaskChildOf`, `TaskChildren`). Task events derive `Reflect`.
- `spawn_task` no longer errors with `NotAnActorTask` when the parent task finished between
  queueing the spawn and flushing it. The pre-spawned task entities are despawned instead of
  leaking.

## [0.1.0] - 2026-09-02

### Added

- Initial public release of the library.
