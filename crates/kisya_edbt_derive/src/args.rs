//! Minimal parser for `#[attr(flag, key = value, ...)]` arguments.
//!
//! venial leaves attribute contents as raw tokens, so this splits them on
//! top-level commas, keeping commas inside `<...>` (e.g. `task = Foo<A, B>`).

use proc_macro2::{Ident, Spacing, Span, TokenTree};
use venial::{Attribute, AttributeValue, Error, GenericParamList};

/// One `flag` or `key = value` argument.
pub struct Arg {
    pub key: Ident,
    pub value: Option<Vec<TokenTree>>,
}

impl Arg {
    /// Ensure this argument is a bare flag.
    pub fn flag(&self) -> Result<(), Error> {
        match &self.value {
            None => Ok(()),
            Some(_) => Err(self.error(format!("`{}` does not take a value", self.key))),
        }
    }

    /// Get a value of a `key = value` argument.
    pub fn value(&self) -> Result<&[TokenTree], Error> {
        self.value.as_deref().ok_or_else(|| {
            self.error(format!("`{}` expects a value: `{} = ...`", self.key, self.key))
        })
    }

    pub fn error(&self, message: impl std::fmt::Display) -> Error {
        Error::new_at_span(self.key.span(), message)
    }
}

/// Arguments of every attribute named `name`, in order.
pub fn parse_attrs(attrs: &[Attribute], name: &str) -> Result<Vec<Arg>, Error> {
    let mut args = vec![];
    for attr in attrs {
        if !attr.get_single_path_segment().is_some_and(|ident| ident == name) {
            continue;
        }
        match &attr.value {
            AttributeValue::Group(_, tokens) => args.extend(parse_args(tokens)?),
            AttributeValue::Empty => {},
            AttributeValue::Equals(punct, _) => {
                return Err(Error::new_at_span(
                    punct.span(),
                    format!("expected `#[{name}(...)]`, not `#[{name} = ...]`"),
                ));
            },
        }
    }
    Ok(args)
}

pub fn parse_args(tokens: &[TokenTree]) -> Result<Vec<Arg>, Error> {
    split_top_level(tokens).into_iter().filter(|chunk| !chunk.is_empty()).map(parse_arg).collect()
}

fn parse_arg(chunk: &[TokenTree]) -> Result<Arg, Error> {
    let (key, rest) = match chunk {
        [TokenTree::Ident(key), rest @ ..] => (key.clone(), rest),
        [other, ..] => return Err(Error::new_at_span(other.span(), "expected an identifier")),
        [] => unreachable!("empty chunks are skipped"),
    };

    let value = match rest {
        [] => None,
        [TokenTree::Punct(eq), value @ ..] if eq.as_char() == '=' => {
            if value.is_empty() {
                return Err(Error::new_at_span(eq.span(), format!("`{key} =` expects a value")));
            }
            Some(value.to_vec())
        },
        [other, ..] => {
            return Err(Error::new_at_span(other.span(), "expected `=` or `,`"));
        },
    };

    Ok(Arg { key, value })
}

/// Split on commas outside of angle brackets. `->` is not a closing bracket.
fn split_top_level(tokens: &[TokenTree]) -> Vec<&[TokenTree]> {
    let mut chunks = vec![];
    let mut depth = 0usize;
    let mut start = 0;
    let mut prev_arrow_head = false;

    for (i, token) in tokens.iter().enumerate() {
        let TokenTree::Punct(punct) = token else {
            prev_arrow_head = false;
            continue;
        };
        match punct.as_char() {
            '<' => depth += 1,
            '>' if !prev_arrow_head => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                chunks.push(&tokens[start..i]);
                start = i + 1;
            },
            _ => {},
        }
        prev_arrow_head = punct.as_char() == '-' && punct.spacing() == Spacing::Joint;
    }
    chunks.push(&tokens[start..]);
    chunks
}

/// Span of the first token, or the call site for an empty slice.
pub fn span_of(tokens: &[TokenTree]) -> Span {
    tokens.first().map_or_else(Span::call_site, TokenTree::span)
}

/// Store `value` into `slot` unless it was already set.
pub fn set_once<T>(arg: &Arg, slot: &mut Option<T>, value: T, what: &str) -> Result<(), Error> {
    if slot.is_some() {
        return Err(arg.error(format!("{what} is already set")));
    }
    *slot = Some(value);
    Ok(())
}

/// Generic defaults are kept by venial inside bound tokens, and would end up in
/// `impl<...>`, where they are not allowed.
pub fn reject_generic_defaults(generics: &Option<GenericParamList>) -> Result<(), Error> {
    let params = generics.iter().flat_map(|list| list.params.iter()).map(|(param, _)| param);
    for bound in params.filter_map(|param| param.bound.as_ref()) {
        let mut depth = 0usize;
        for token in &bound.tokens {
            let TokenTree::Punct(punct) = token else { continue };
            match punct.as_char() {
                '<' => depth += 1,
                '>' => depth = depth.saturating_sub(1),
                '=' if depth == 0 => {
                    return Err(Error::new_at_span(
                        punct.span(),
                        "generic parameter defaults are not supported, remove the default",
                    ));
                },
                _ => {},
            }
        }
    }
    Ok(())
}
