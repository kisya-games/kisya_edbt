# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- `TaskFinishedEvent`, `ChildTaskFinishedEvent` and `ChildTaskSpawnedEvent` events, with
  `TaskFinished<B>`, `ChildTaskFinished<B>` and `ChildTaskSpawned<B>` as their `EventPattern`s.
- `TaskAdded` type-alias for `Insert` event entity (used to be just `Add`). Used for
  setup hooks.
- `BehaviourSystems` set to order systems around the behaviour runner.

### Changed
- Bevy 0.20. Observers are now typed as `On<TaskAdded<TaskWorker<N>>>` instead of
  `On<TaskAdded, TaskWorker<N>>`, same for the other task events.
- `BehaviourRunnerCycles` now tracks spawned task entities and check them upon deciding
  whether or not to rerun a new cycle. This results in a 10-40% speedup all across the benchmark.
- `SleepingTask` is not an enum, which allows `TaskRef`/`TaskMut` `IS_ARCHETYPAL` to be `false`.
  This means that puttiing tasks to sleep and awaking them isn't an archetype change.
  The results are a massive 40-90% speedup of multiframe tasks.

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
