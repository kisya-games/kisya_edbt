use bevy::prelude::*;
use kisya_edbt::{core::node::NodeValidationError, prelude::*};

#[derive(Reflect, Default, BehaviourNode)]
#[behaviour_node(
    info = slots(condition(name = "Guard"), then_action, fallback(optional)),
    task = (),
)]
struct GuardNode;

#[derive(Reflect, Default, BehaviourNode)]
#[behaviour_node(info = decorator, task = CountdownTask, build_task)]
struct CountdownNode {
    from: u32,
}

impl CountdownNode {
    fn build_task(&self) -> CountdownTask { CountdownTask { left: self.from } }
}

#[derive(Reflect, Default, Debug, PartialEq)]
struct CountdownTask {
    left: u32,
}

#[derive(Reflect, Default, BehaviourNode)]
#[behaviour_node(info = leaf, task = ())]
struct PlainNode;

#[derive(Reflect, Default, BehaviourNode)]
#[behaviour_node(info = leaf, task = CountdownTask, build_task = half_task)]
struct HalfNode {
    from: u32,
}

fn half_task(node: &HalfNode) -> CountdownTask { CountdownTask { left: node.from / 2 } }

fn guard_tree(children: usize) -> BehaviourTree {
    let mut tree = BehaviourTree::new(GuardNode);
    let root = tree.get_root_id();
    for _ in 0..children {
        tree.push_child(root, WaitNode::frames(1));
    }
    tree
}

fn with_guard_info<R>(tree: &BehaviourTree, f: impl FnOnce(GuardNodeInfo) -> R) -> R {
    let id = TreeNodeId { node: tree.get_root_id(), tree: AssetId::default() };
    let node = NodeRef::<GuardNode>::try_new(id, tree).unwrap();
    f(node.info())
}

#[test]
fn slot_names_and_count() {
    with_guard_info(&guard_tree(0), |info| {
        assert_eq!(info.available_slots(), 3);
        assert_eq!(info.slot_name(0).as_deref(), Some("Guard"));
        assert_eq!(info.slot_name(1).as_deref(), Some("Then Action"));
        assert_eq!(info.slot_name(2).as_deref(), Some("Fallback"));
        assert_eq!(info.slot_name(3), None);
    });
}

#[test]
fn validation_uses_required_and_optional_slots() {
    for (children, expected) in [(0, Some(2)), (1, Some(2)), (2, None), (3, None), (4, Some(3))] {
        let tree = guard_tree(children);
        with_guard_info(&tree, |info| match (info.validate(), expected) {
            (Ok(()), None) => {},
            (Err(NodeValidationError::TooFewChildren(len, 2)), Some(2)) => {
                assert_eq!(len, children)
            },
            (Err(NodeValidationError::TooMuchChildren(len, 3)), Some(3)) => {
                assert_eq!(len, children)
            },
            (result, _) => panic!("{children} children: unexpected {result:?}"),
        });
    }
}

#[test]
fn named_accessors() {
    let tree = guard_tree(2);
    with_guard_info(&tree, |info| {
        assert_eq!(info.len(), 2);
        assert!(!info.is_empty());
        assert_eq!(info.condition(), info.get_child(0));
        assert_eq!(info.then_action(), info.get_child(1));
        assert!(info.condition().is_some());
        assert!(info.then_action().is_some());
        assert_eq!(info.fallback(), None);
    });
}

#[test]
fn node_info_kind_and_task() {
    assert_eq!(BehaviourNode::build_task(&CountdownNode { from: 3 }), CountdownTask { left: 3 });
    assert_eq!(BehaviourNode::build_task(&HalfNode { from: 8 }), CountdownTask { left: 4 });
    let () = BehaviourNode::build_task(&PlainNode);

    let tree = BehaviourTree::new(CountdownNode::default());
    let id = TreeNodeId { node: tree.get_root_id(), tree: AssetId::default() };
    let node = NodeRef::<CountdownNode>::try_new(id, &tree).unwrap();
    let info: DecoratorNodeInfo = node.info();
    assert_eq!(info.validate().unwrap_err().to_string(), NodeValidationError::IsEmpty.to_string());
}
