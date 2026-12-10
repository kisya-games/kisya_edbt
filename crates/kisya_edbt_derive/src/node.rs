use proc_macro2::{TokenStream, TokenTree};
use quote::{format_ident, quote, quote_spanned};
use venial::{Error, Item};

use crate::{
    args::{parse_attrs, reject_generic_defaults, set_once, span_of},
    slots,
};

const ATTRIBUTE: &str = "behaviour_node";

enum InfoKind {
    Leaf,
    Decorator,
    Composite,
    Slots(Vec<slots::SlotDef>),
    Custom(Vec<TokenTree>),
}

pub fn derive(item: Item) -> Result<TokenStream, Error> {
    let (attrs, vis, name, generics, where_clause) = match &item {
        Item::Struct(s) => {
            (&s.attributes, &s.vis_marker, &s.name, &s.generic_params, &s.where_clause)
        },
        Item::Enum(e) => {
            (&e.attributes, &e.vis_marker, &e.name, &e.generic_params, &e.where_clause)
        },
        _ => {
            return Err(Error::new("BehaviourNode can only be derived for structs and enums"));
        },
    };

    reject_generic_defaults(generics)?;

    let mut info = None;
    let mut task = None;
    let mut build_task = None;

    for arg in parse_attrs(attrs, ATTRIBUTE)? {
        match arg.key.to_string().as_str() {
            "info" => {
                let value = arg.value()?;
                set_once(&arg, &mut info, parse_info(value)?, "info")?;
            },
            "task" => set_once(&arg, &mut task, arg.value()?.to_vec(), "task")?,
            "build_task" => {
                set_once(&arg, &mut build_task, (arg.key.clone(), arg.value.clone()), "build_task")?
            },
            _ => {
                return Err(arg.error(
                    "unknown behaviour_node attribute, expected `info`, `task` or `build_task`",
                ));
            },
        }
    }

    let usage = "expected `#[behaviour_node(info = ..., task = ...)]`, \
                 e.g. `#[behaviour_node(info = leaf, task = ())]`";
    let Some(info) = info else {
        return Err(Error::new_at_span(name.span(), format!("missing `info`, {usage}")));
    };
    let Some(task) = task else {
        return Err(Error::new_at_span(name.span(), format!("missing `task`, {usage}")));
    };

    let node = quote!(::kisya_edbt::core::node);
    let mut extra = TokenStream::new();
    let info = match info {
        InfoKind::Leaf => quote!(#node::LeafNodeInfo<'__info>),
        InfoKind::Decorator => quote!(#node::DecoratorNodeInfo<'__info>),
        InfoKind::Composite => quote!(#node::CompositeNodeInfo<'__info>),
        InfoKind::Custom(path) => quote!(#(#path)*<'__info>),
        InfoKind::Slots(slots) => {
            let info_name = format_ident!("{}Info", name);
            extra = slots::generate(&slots, vis, name, &info_name);
            quote!(#info_name<'__info>)
        },
    };
    let build_task = match build_task {
        Some((_, Some(path))) => quote! {
            fn build_task(&self) -> Self::Task { (#(#path)*)(self) }
        },
        // Inherent `build_task` shadows the trait one. If it is missing, this
        // calls itself: `unconditional_recursion` turns it into an error, and
        // spanning to the attribute keeps rustc from skipping macro code.
        Some((key, None)) => quote_spanned! {key.span()=>
            #[deny(unconditional_recursion)]
            fn build_task(&self) -> Self::Task { Self::build_task(self) }
        },
        None => quote! {
            fn build_task(&self) -> Self::Task {
                <Self::Task as ::core::default::Default>::default()
            }
        },
    };

    let ty_generics = generics.as_ref().map(|g| g.as_inline_args());

    Ok(quote! {
        impl #generics #node::BehaviourNode for #name #ty_generics #where_clause {
            type Info<'__info> = #info;
            type Task = #(#task)*;

            #build_task
        }

        #extra
    })
}

fn parse_info(value: &[TokenTree]) -> Result<InfoKind, Error> {
    match value {
        [TokenTree::Ident(ident)] if ident == "leaf" => Ok(InfoKind::Leaf),
        [TokenTree::Ident(ident)] if ident == "decorator" => Ok(InfoKind::Decorator),
        [TokenTree::Ident(ident)] if ident == "composite" => Ok(InfoKind::Composite),
        [TokenTree::Ident(ident), TokenTree::Group(group)] if ident == "slots" => {
            Ok(InfoKind::Slots(slots::parse(group)?))
        },
        [TokenTree::Ident(ident)] if ident == "slots" => Err(Error::new_at_span(
            ident.span(),
            "`slots` needs a list of slots, e.g. `slots(condition, action(optional))`",
        )),
        path => {
            if path.iter().any(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == '<')) {
                return Err(Error::new_at_span(
                    span_of(path),
                    "omit generic arguments, the info lifetime is added by the macro",
                ));
            }
            Ok(InfoKind::Custom(path.to_vec()))
        },
    }
}
