//! Derive macros for [`kisya_edbt`](https://docs.rs/kisya_edbt).
//!
//! Use them through `kisya_edbt` re-exports rather than depending on this
//! crate directly: generated code refers to `::kisya_edbt`.

#![warn(missing_docs)]

mod args;
mod node;
mod slots;

use proc_macro::TokenStream;
use venial::{Error, Item};

fn expand(
    input: TokenStream,
    derive: fn(Item) -> Result<proc_macro2::TokenStream, Error>,
) -> TokenStream {
    venial::parse_item(input.into())
        .and_then(derive)
        .unwrap_or_else(|err| err.to_compile_error())
        .into()
}

/// Implements `BehaviourNode` for a struct or an enum.
///
/// Requires a `#[behaviour_node(info = ..., task = ...)]` attribute:
///
/// - `info`: how the node accesses its children.
///   - `leaf`, `decorator` or `composite`: use `LeafNodeInfo`,
///     `DecoratorNodeInfo` or `CompositeNodeInfo`.
///   - `slots(...)`: generate a `{Node}Info` type with one named child per
///     slot, in order. Each slot is `name` or `name(options)`, with options
///     `name = "..."` (shown in editors, defaults to the slot in title case)
///     and `optional` (node is valid without this child, must come after
///     required slots). The info gets one `fn <slot>(&self) ->
///     Option<TreeNodeId>` per slot, plus `len`, `is_empty` and `get_child`.
///   - Any other type: your own `BehaviourNodeInfo` implementation. Its only
///     lifetime is added by the macro, so write `info = MyInfo`, not `info =
///     MyInfo<'a>`.
/// - `task`: node's task type, `()` for nodes without one. Built with `Default`
///   unless `build_task` is set.
/// - `build_task` (optional): build a task with your own `fn build_task(&self)
///   -> Task` on the node, like `#[component(on_add)]` in bevy. Use `build_task
///   = path` to call a function with a different name.
///
/// ```ignore
/// #[derive(Reflect, Default, BehaviourNode)]
/// #[behaviour_node(info = leaf, task = ())]
/// struct PenNode {
///     down: bool,
/// }
///
/// #[derive(Reflect, Default, BehaviourNode)]
/// #[behaviour_node(
///     info = slots(condition(name = "If"), then_branch, else_branch(optional)),
///     task = BranchTask,
///     build_task,
/// )]
/// struct BranchNode;
/// ```
#[proc_macro_derive(BehaviourNode, attributes(behaviour_node))]
pub fn derive_behaviour_node(input: TokenStream) -> TokenStream { expand(input, node::derive) }
