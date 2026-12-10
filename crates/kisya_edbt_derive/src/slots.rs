//! `info = slots(...)`: generates a `{Node}Info` with one named child per slot.

use proc_macro2::{Delimiter, Group, Ident, Literal, TokenStream, TokenTree};
use quote::quote;
use venial::{Error, VisMarker};

use crate::args::{Arg, parse_args, set_once, span_of};

/// Methods of the generated info, which slot accessors cannot shadow.
const RESERVED: &[&str] = &[
    "len",
    "is_empty",
    "get_child",
    "from_id_and_tree",
    "validate",
    "available_slots",
    "slot_name",
];

pub struct SlotDef {
    ident: Ident,
    name: Literal,
    optional: bool,
}

/// Parse `(condition(name = "If"), then_branch, else_branch(optional))`.
pub fn parse(group: &Group) -> Result<Vec<SlotDef>, Error> {
    if group.delimiter() != Delimiter::Parenthesis {
        return Err(Error::new_at_span(group.span(), "expected `slots(...)`"));
    }

    let tokens: Vec<_> = group.stream().into_iter().collect();
    let mut slots: Vec<SlotDef> = vec![];
    for chunk in tokens.split(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ',')) {
        let (ident, args) = match chunk {
            [] => continue,
            [TokenTree::Ident(ident)] => (ident.clone(), vec![]),
            [TokenTree::Ident(ident), TokenTree::Group(group)]
                if group.delimiter() == Delimiter::Parenthesis =>
            {
                let inner: Vec<_> = group.stream().into_iter().collect();
                (ident.clone(), parse_args(&inner)?)
            },
            other => {
                return Err(Error::new_at_span(
                    span_of(other),
                    "expected a slot, e.g. `condition` or `condition(name = \"If\", optional)`",
                ));
            },
        };
        slots.push(parse_slot(ident, &args, slots.last())?);
    }

    if slots.is_empty() {
        return Err(Error::new_at_span(
            group.span(),
            "`slots` needs at least one slot, use `info = leaf` for nodes without children",
        ));
    }
    Ok(slots)
}

fn parse_slot(ident: Ident, args: &[Arg], previous: Option<&SlotDef>) -> Result<SlotDef, Error> {
    let plain = ident.to_string();
    let plain = plain.strip_prefix("r#").unwrap_or(&plain).to_owned();
    if RESERVED.contains(&plain.as_str()) {
        return Err(Error::new_at_span(
            ident.span(),
            format!("`{plain}` clashes with a generated info method, rename this slot"),
        ));
    }

    let mut name = None;
    let mut optional = None;
    for arg in args {
        match arg.key.to_string().as_str() {
            "name" => {
                let value = arg.value()?;
                let [TokenTree::Literal(lit)] = value else {
                    return Err(Error::new_at_span(span_of(value), "expected a string literal"));
                };
                if !lit.to_string().starts_with('"') {
                    return Err(Error::new_at_span(lit.span(), "expected a string literal"));
                }
                set_once(arg, &mut name, lit.clone(), "slot name")?;
            },
            "optional" => {
                arg.flag()?;
                set_once(arg, &mut optional, (), "optional")?;
            },
            _ => return Err(arg.error("unknown slot option, expected `name` or `optional`")),
        }
    }
    let optional = optional.is_some();

    if !optional && previous.is_some_and(|slot| slot.optional) {
        return Err(Error::new_at_span(
            ident.span(),
            "required slot cannot follow an optional one, move it before optional slots",
        ));
    }

    let name = name.unwrap_or_else(|| Literal::string(&title_case(&plain)));
    Ok(SlotDef { ident, name, optional })
}

/// Generate `{Node}Info<'a>` and its `BehaviourNodeInfo` implementation.
pub fn generate(
    slots: &[SlotDef],
    vis: &Option<VisMarker>,
    node_name: &Ident,
    info_name: &Ident,
) -> TokenStream {
    let krate = quote!(::kisya_edbt);
    let node = quote!(#krate::core::node);
    let max = slots.len();
    let min = slots.iter().filter(|slot| !slot.optional).count();
    let indices: Vec<_> = (0..max).collect();
    let names: Vec<_> = slots.iter().map(|slot| &slot.name).collect();

    let validate = if min == max {
        quote! {
            if len != #max {
                return Err(#node::NodeValidationError::InvalidChildCount(len, #max));
            }
        }
    } else {
        let too_few = (min > 0).then(|| {
            quote! {
                if len < #min {
                    return Err(#node::NodeValidationError::TooFewChildren(len, #min));
                }
            }
        });
        quote! {
            if len > #max {
                return Err(#node::NodeValidationError::TooMuchChildren(len, #max));
            }
            #too_few
        }
    };

    let accessors = slots.iter().zip(0usize..).map(|(slot, index)| {
        let ident = &slot.ident;
        let doc = format!("Child in the {} slot, if there is one.", slot.name);
        quote! {
            #[doc = #doc]
            #vis fn #ident(&self) -> ::core::option::Option<#node::TreeNodeId> {
                self.get_child(#index)
            }
        }
    });

    let doc = format!("Info for [`{node_name}`], generated by `#[derive(BehaviourNode)]`.");

    quote! {
        #[doc = #doc]
        #[derive(Clone, Copy)]
        #vis struct #info_name<'a> {
            id: #node::TreeNodeId,
            tree: &'a #krate::core::tree::BehaviourTree,
        }

        impl<'a> #node::BehaviourNodeInfo<'a> for #info_name<'a> {
            fn from_id_and_tree(
                id: #node::TreeNodeId,
                tree: &'a #krate::core::tree::BehaviourTree,
            ) -> Self {
                Self { id, tree }
            }

            fn validate(&self) -> ::core::result::Result<(), #node::NodeValidationError> {
                let len = self.len();
                #validate
                Ok(())
            }

            fn available_slots(&self) -> usize { #max }

            fn slot_name(
                &self,
                index: usize,
            ) -> ::core::option::Option<::std::borrow::Cow<'static, str>> {
                match index {
                    #(#indices => Some(::std::borrow::Cow::Borrowed(#names)),)*
                    _ => None,
                }
            }
        }

        impl #info_name<'_> {
            /// Return number of children this node actually has.
            #vis fn len(&self) -> usize { self.tree.get_children_len(self.id.node) }

            /// Check if this node has no children at all.
            #vis fn is_empty(&self) -> bool { self.len() == 0 }

            /// Try to get a child node at `index`, regardless of slots.
            #vis fn get_child(&self, index: usize) -> ::core::option::Option<#node::TreeNodeId> {
                self.tree
                    .get_child_id(self.id.node, index)
                    .map(|node| #node::TreeNodeId { node, tree: self.id.tree })
            }

            #(#accessors)*
        }
    }
}

/// `then_branch` -> `Then Branch`.
fn title_case(ident: &str) -> String {
    ident
        .split('_')
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
        })
        .collect::<Vec<_>>()
        .join(" ")
}
