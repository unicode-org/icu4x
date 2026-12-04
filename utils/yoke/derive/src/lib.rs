// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

// https://github.com/unicode-org/icu4x/blob/main/documents/process/boilerplate.md#library-annotations
// #![cfg_attr(not(any(test, doc)), no_std)]
#![cfg_attr(
    not(test),
    deny(
        clippy::indexing_slicing,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
    )
)]
#![warn(missing_docs)]

//! Custom derives for `Yokeable` from the `yoke` crate.

mod lifetimes;
mod visitor;

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::quote;
use syn::ext::IdentExt as _;
use syn::spanned::Spanned;
use syn::{parse_macro_input, parse_quote, DeriveInput, GenericParam, Ident, WherePredicate};
use synstructure::Structure;

use self::lifetimes::{custom_lt, ignored_lifetime_ident, replace_lifetime, static_lt};
use self::visitor::{
    check_parameter_for_bound_lts, check_type_for_parameters, check_where_clause_for_bound_lts,
    CheckResult,
};

/// Custom derive for `yoke::Yokeable`.
///
/// If your struct contains `zerovec::ZeroMap`, then the compiler will not
/// be able to guarantee the lifetime covariance due to the generic types on
/// the `ZeroMap` itself. You must add the following attribute in order for
/// the custom derive to work with `ZeroMap`.
///
/// ```rust,ignore
/// #[derive(Yokeable)]
/// #[yoke(prove_covariance_manually)]
/// ```
///
/// Beyond this case, if the derive fails to compile due to lifetime issues, it likely
/// means that the lifetime is not covariant and `Yokeable` is not safe to implement.
#[proc_macro_derive(Yokeable, attributes(yoke))]
pub fn yokeable_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    TokenStream::from(yokeable_derive_impl(&input))
}

/// A small amount of metadata about a field of the yokeable type
struct FieldParamUsage {
    uses_lt: bool,
    uses_ty: bool,
}

impl From<CheckResult> for FieldParamUsage {
    fn from(value: CheckResult) -> Self {
        Self {
            uses_lt: value.uses_lifetime_param,
            uses_ty: value.uses_type_params,
        }
    }
}

fn yokeable_derive_impl(input: &DeriveInput) -> TokenStream2 {
    let name = &input.ident;
    let tybounds = input
        .generics
        .params
        .iter()
        .filter_map(|param| {
            match param {
                GenericParam::Lifetime(_) => None,
                GenericParam::Type(ty) => {
                    // Strip out param defaults, we don't need them in the impl
                    let mut ty = ty.clone();
                    ty.default = None;
                    Some(GenericParam::Type(ty))
                }
                // TODO: support const-generics in a future PR
                // GenericParam::Const(const_param) => {
                //     // Strip out param defaults, we don't need them in the impl
                //     let mut const_param = const_param.clone();
                //     const_param.eq_token = None;
                //     const_param.default = None;
                //     Some(GenericParam::Const(const_param))
                // }
                GenericParam::Const(_) => None,
            }
        })
        .collect::<Vec<_>>();
    let typarams = tybounds
        .iter()
        .map(|param| match param {
            // We filtered out lifetime parameters
            GenericParam::Lifetime(_) => unreachable!(),
            GenericParam::Type(ty) => ty.ident.clone(),
            // TODO: support const-generics in a future PR
            // GenericParam::Const(const_param) => const_param.ident.clone(),
            GenericParam::Const(_) => unreachable!(),
        })
        .collect::<Vec<_>>();
    let wherebounds = input
        .generics
        .where_clause
        .iter()
        .flat_map(|wc| wc.predicates.iter())
        // If some future version of Rust adds more than just lifetime and type where-bound
        // predicates, we may want to match more predicates.
        .filter(|p| matches!(p, WherePredicate::Type(_)))
        .collect::<Vec<_>>();
    // We require all type parameters be 'static, otherwise
    // the Yokeable impl becomes really unwieldy to generate safely.
    let static_bounds: Vec<WherePredicate> = tybounds
        .iter()
        .filter_map(|param| {
            if let GenericParam::Type(ty) = param {
                let ty = &ty.ident;
                Some(parse_quote!(#ty: 'static))
            } else {
                None
            }
        })
        .collect();
    // Above idents are *not* `unraw`d, because they may be emitted by the derive
    // (so they might actually need to be raw).

    // Either the `unraw`d first lifetime parameter of the yokeable, or some ignored ident.
    // This parameter affects `uses_lifetime_param` values of `CheckResult`s and `uses_lt`
    // values of `FieldParamUsage`, but those values only impact the generated code if there
    // is at least one lifetime parameter; therefore, the random ident doesn't matter.
    let lt_param = input
        .generics
        .lifetimes()
        .next()
        .map_or_else(ignored_lifetime_ident, |lt| lt.lifetime.ident.unraw());
    let typarams_env = tybounds
        .iter()
        .filter_map(|param| {
            if let GenericParam::Type(ty) = param {
                Some(ty.ident.unraw())
            } else {
                None
            }
        })
        .collect();
    let mut underscores_for_lt = 0;

    // We need to do this analysis even before the case where there are zero lifetime parameters
    // in order to choose a `'__[underscores]__yoke` lifetime.
    // We need to check:
    // - trait bounds on generic type parameters
    // - default types for generic type parameters
    // - type bounds on const generic parameters
    // - where-bounds
    // - field types
    // Checking lifetime parameters and default values for const generic parameters isn't
    // particularly useful, but does no harm, so the simplest approach to knock out the first three
    // is to just check every parameter.
    for param in &input.generics.params {
        underscores_for_lt = underscores_for_lt.max(check_parameter_for_bound_lts(param));
    }
    if let Some(where_clause) = &input.generics.where_clause {
        underscores_for_lt = underscores_for_lt.max(check_where_clause_for_bound_lts(where_clause));
    }

    let structure = {
        let mut structure = Structure::new(input);
        structure
            .bind_with(|_| synstructure::BindStyle::RefMut)
            .binding_name(|_, i| {
                Ident::new(&format!("__yoke_derive_binding_{i}"), Span::mixed_site())
            });
        structure
    };

    // Information from `synstructure::Structure`, whose ordering of fields is deterministic.
    // Note that it's crucial that we don't filter out any variants or fields from the `Structure`.
    let mut field_info: Vec<FieldParamUsage> = Vec::new();
    // This code creating `field_info` should not be carelessly modified, else it could cause
    // a panic in a below `expect`.
    for variant_info in structure.variants() {
        for field_binding_info in variant_info.bindings() {
            let field = field_binding_info.ast();
            // Note: `lt_param` and everything in `typarams_env` were `unraw`d
            let check_result = check_type_for_parameters(&lt_param, &typarams_env, &field.ty);

            underscores_for_lt = underscores_for_lt.max(check_result.min_underscores_for_yoke_lt);
            field_info.push(check_result.into());
        }
    }
    let field_info = field_info;

    // All usages of the `check_*` functions are above this point,
    // in order to ensure that `yoke_lt` is correct.
    let (yoke_lt, bound_lt) = {
        let underscores = "_".repeat(underscores_for_lt);
        (
            format!("'{underscores}yoke"),
            format!("'_{underscores}yoke"),
        )
    };
    // This is used where the `Yokeable<'a>` trait uses `'a` by default
    let yoke_lt = custom_lt(&yoke_lt);
    // This is used where the `Yokeable<'a>` trait uses `'b` by default
    let bound_lt = custom_lt(&bound_lt);

    let mut lts = input.generics.lifetimes();

    if lts.next().is_none() {
        // There are 0 lifetime parameters.

        return quote! {
            // This is safe because there are no lifetime parameters, and `type Output = Self`.
            unsafe impl<#yoke_lt, #(#tybounds),*> yoke::Yokeable<#yoke_lt>
            for #name<#(#typarams),*>
            where
                #(#static_bounds,)*
                #(#wherebounds,)*
                Self: Sized
            {
                type Output = Self;
                #[inline]
                fn transform(&self) -> &Self::Output {
                    self
                }
                #[inline]
                fn transform_owned(self) -> Self::Output {
                    self
                }
                #[inline]
                unsafe fn make(this: Self::Output) -> Self {
                    this
                }
                #[inline]
                fn transform_mut<F>(&#yoke_lt mut self, f: F)
                where
                    F: 'static + for<#bound_lt> FnOnce(&#bound_lt mut Self::Output) {
                    f(self)
                }
            }
        };
    };

    if lts.next().is_some() {
        // We already extracted one lifetime into `source_lt`, so this means there are
        // multiple lifetimes.
        return syn::Error::new(
            input.generics.span(),
            "derive(Yokeable) cannot have multiple lifetime parameters",
        )
        .to_compile_error();
    }

    let manual_covariance = input.attrs.iter().any(|a| {
        if a.path().is_ident("yoke") {
            if let Ok(i) = a.parse_args::<Ident>() {
                if i == "prove_covariance_manually" {
                    return true;
                }
            }
        }
        false
    });

    if !manual_covariance {
        // This is safe because as long as `transform()` compiles,
        // we can be sure that `'a` is a covariant lifetime on `Self`.
        // (Using `'a` as shorthand for `#yoke_lt`.)
        //
        // In particular, the operand of `&raw const` is not a location where implicit
        // type coercion can occur, so the type of `&raw const self` is `*const &'a Self`.
        // The RHS of a `let` with an explicit type annotation allows type coercion, so
        // `transform` checks that `*const &'a Self` can coerce to `*const &'a Self::Output`.
        // Most of the possible type coercions
        // (listed at https://doc.rust-lang.org/reference/type-coercions.html)
        // do not apply, other than subtyping coercions and transitive coercions (which do
        // not add anything beyond subtyping coercions). In particular, there's nothing
        // like a `DerefRaw` on `*const T`, and `&'a Self` does not implement
        // `Unsize<&'a Self::Output>` (`Unsize` only targets slices, trait objects,
        // or structs, never references), so there cannot be an unsizing coercion from
        // `*const &'a Self` to `*const &'a Self::Output`. Therefore, `transform` compiles
        // if and only if a subtyping coercion is possible; this requires that `Self` must
        // be a subtype of `Self::Output`, just as `&'static T` is a subtype of `&'a T`
        // (for `T: 'static`). This ensures covariance.
        //
        // This will not work for structs involving ZeroMap since
        // the compiler does not know that ZeroMap is covariant.
        //
        // This custom derive can be improved to handle this case when necessary,
        // with `prove_covariance_manually`.
        return quote! {
            unsafe impl<#yoke_lt, #(#tybounds),*> yoke::Yokeable<#yoke_lt>
            for #name<'static, #(#typarams),*>
            where
                #(#static_bounds,)*
                #(#wherebounds,)*
                // Adding `Self: Sized` here doesn't work.
                // `for<#bound_lt> #name<#bound_lt, #(#typarams),*>: Sized`
                // might work, though. Since these trait bounds are very finicky, it's best to just
                // not try unless necessary.
            {
                type Output = #name<#yoke_lt, #(#typarams),*>;
                #[inline]
                fn transform(&#yoke_lt self) -> &#yoke_lt Self::Output {
                    if false {
                        let _: *const &#yoke_lt Self::Output = &raw const self;
                    }
                    self
                }
                #[inline]
                fn transform_owned(self) -> Self::Output {
                    self
                }
                #[inline]
                unsafe fn make(from: Self::Output) -> Self {
                    ::core::mem::transmute::<Self::Output, Self>(from)
                }
                #[inline]
                fn transform_mut<F>(&#yoke_lt mut self, f: F)
                where
                    F: 'static + for<#bound_lt> FnOnce(&#bound_lt mut Self::Output) {
                    let y = unsafe { &mut *(self as *mut Self as *mut Self::Output) };
                    f(y)
                }
            }
        };
    }

    let output_structure = {
        let mut structure = Structure::new(input);
        structure
            .bind_with(|_| synstructure::BindStyle::RefMut)
            .binding_name(|_, i| {
                Ident::new(&format!("__yoke_derive_output_{i}"), Span::mixed_site())
            });
        structure
    };
    let is_multi_variant = structure.variants().len() > 1;
    let self_ident = Ident::new("__self", Span::mixed_site());
    let output_ident = Ident::new("__output", Span::mixed_site());

    // `prove_covariance_manually` requires additional bounds
    let mut manual_proof_bounds: Vec<WherePredicate> = Vec::new();
    let mut field_checks = TokenStream2::new();
    let mut field_info = field_info.into_iter();

    // See `synstructure::Structure::each` and `synstructure::VariantInfo::each`
    // for the setup of the two `*_checks` token streams. We can elide some brackets compared
    // to `synstructure`, since we know that each check defines no local variables, items, etc.

    // We iterate over the fields of `structure` in the same way that `field_info` was created.
    for (variant_info, output_variant_info) in
        structure.variants().iter().zip(output_structure.variants())
    {
        let mut variant_check_body = TokenStream2::new();

        for (field_binding_info, output_binding_info) in variant_info
            .bindings()
            .iter()
            .zip(output_variant_info.bindings())
        {
            let field = field_binding_info.ast();
            let field_binding = &field_binding_info.binding;
            let output_binding = &output_binding_info.binding;

            // This invariant is somewhat complicated, but immutable variables, iteration order,
            // and creating/using one `FieldParamUsage per iteration ensure that `field_info`
            // has an entry for this field (and it refers to the expected field).
            #[expect(
                clippy::expect_used,
                reason = "See above comment; this should never panic"
            )]
            let FieldParamUsage { uses_lt, uses_ty } = field_info
                .next()
                .expect("fields of an unmutated synstructure::Structure should remain the same");

            // For field types that don't use type or lifetime parameters, we don't add `Yokeable`
            // or `'static` where-bounds, and the field is required to unconditionally meet a
            // `'static` requirement (in its output form).
            //
            // For field types that use the lifetime parameter but no type parameters, we also don't
            // add any where-bounds, and the field is required to unconditionally meet a
            // `Yokeable` requirement (in its static yokeable form).
            // (The compiler should be able to figure out whether that requirement is satisfied.
            // A where-bound is intentionally avoided, to avoid letting `derive(Yokeable)`
            // compile on a struct when it's statically known that the where-bound is never
            // satisfied.)
            //
            // For field types that use a type parameter but not the lifetime parameter, the field
            // is assumed not to borrow from the cart and is therefore required to be `'static`
            // (in its output form), and a where-bound is added for this field being `'static`.
            //
            // For field types that use both the lifetime parameter and type parameters, the
            // field is required to be `Yokeable` (in its static form). Since there may be complex
            // preconditions to `FieldTy: Yokeable` that need to be satisfied, a where-bound
            // requires that `FieldTy<'static>: Yokeable<#yoke_lt, Output = FieldTy<#yoke_lt>>`.
            // This requirement is also tested on the field's static yokeable form.

            // Note: if `field.ty` involves a non-pure macro type, each time it's evaluated, it
            // could be a different type. The where-bounds are relied on to make the impl compile
            // in sane cases, *not* for soundness. Our `transform_mut()` impl does not blindly
            // assume that the fields' types implement `Yokeable` or `'static`, regardless of
            // these bounds.
            if uses_ty {
                let fty_static = replace_lifetime(&lt_param, &field.ty, static_lt());
                if uses_lt {
                    let fty_output = replace_lifetime(&lt_param, &field.ty, yoke_lt.clone());

                    manual_proof_bounds.push(
                        parse_quote!(#fty_static: yoke::Yokeable<#yoke_lt, Output = #fty_output>),
                    );
                } else {
                    manual_proof_bounds.push(parse_quote!(#fty_static: 'static));
                }
            }
            if uses_lt {
                // `#field_binding` and `#output_binding` are `ref mut` bindings matched from
                // `*#self_ident` (`Self`) and `*#output_ident` (`Self::Output`), giving invariant
                // references `&'yoke mut FieldStatic` and `&'yoke mut FieldOutput`.
                //
                // The operand of `&raw const` is not a coercion site, and passing
                // `*const &'yoke mut Field` to `*const &'yoke mut T` allows no deref or unsizing
                // coercion (`Unsize` targets only slices, trait objects, or structs, never a
                // reference type `&'yoke mut T`). Because `&mut` is invariant over its pointee
                // type, this pins `T` to `FieldStatic` and `U` to `FieldOutput` up to mutual
                // subtyping.
                //
                // By the same coercion rules (`*const &'yoke T::Output` cannot deref- or
                // unsize-coerce to `*const &'yoke U`), `T: yoke::Yokeable<'yoke>` and `|x| x`
                // (`fn(*const &'yoke T::Output) -> *const &'yoke U`) prove
                // `<FieldStatic as Yokeable<'yoke>>::Output <: FieldOutput`, allowing covariant
                // nested lifetimes while rejecting invariant or contravariant wrappers.
                variant_check_body.extend(quote! {
                    __yoke_derive_require_yokeable::<#yoke_lt, _, _>(
                        &raw const #field_binding,
                        &raw const #output_binding,
                        |x| x,
                    );
                });
            } else {
                // No visible nested lifetimes, so in normal cases `FieldStatic == FieldOutput` and
                // the field is `'static`. Passing both `*const &'yoke mut` pointers for the same
                // `T: 'static` requires `FieldStatic == FieldOutput` and `FieldOutput: 'static`
                // (catching macro types referencing the input lifetime parameter and rejecting
                // contravariant subtypes of `'static` types such as `fn(&'yoke str)`).
                variant_check_body.extend(quote! {
                    __yoke_derive_require_static::<#yoke_lt, _>(
                        &raw const #field_binding,
                        &raw const #output_binding,
                    );
                });
            }
        }

        let pat = variant_info.pat();
        let output_pat = output_variant_info.pat();
        let fallback = if is_multi_variant {
            quote! { _ => {} }
        } else {
            quote! {}
        };
        field_checks.extend(quote! {
            #pat => match *#output_ident {
                #output_pat => { #variant_check_body }
                #fallback
            }
        });
    }

    quote! {
        // SAFETY: `#static_bounds` ensures `Self: 'static`, and `Output` replaces only
        // `#name`'s lifetime parameter with `#yoke_lt`. The exhaustive match in
        // `transform_mut()` verifies that every variant and field is either invariant-equal
        // and `'static` or implements `Yokeable<#yoke_lt>` with `Output <: FieldOutput`,
        // proving `#name` is covariant in its lifetime parameter.
        unsafe impl<#yoke_lt, #(#tybounds),*> yoke::Yokeable<#yoke_lt>
        for #name<'static, #(#typarams),*>
        where
            #(#static_bounds,)*
            #(#wherebounds,)*
            #(#manual_proof_bounds,)*
            // Adding `Self: Sized` here doesn't work.
            // `for<#bound_lt> #name<#bound_lt, #(#typarams),*>: Sized`
            // might work, though. Since these trait bounds are very finicky, it's best to just
            // not try unless necessary.
        {
            type Output = #name<#yoke_lt, #(#typarams),*>;
            #[inline]
            fn transform(&#yoke_lt self) -> &#yoke_lt Self::Output {
                // SAFETY: `Self` and `Self::Output` are the same nominal type differing only in
                // lifetime, so `&Self` and `&Self::Output` have identical layout. The field
                // checks in `transform_mut()` prove covariance, so `*self` is a valid
                // `Self::Output`.
                unsafe { ::core::mem::transmute::<&#yoke_lt Self, &#yoke_lt Self::Output>(self) }
            }
            #[inline]
            fn transform_owned(self) -> Self::Output {
                // SAFETY: `Self` and `Self::Output` are the same nominal type differing only in
                // lifetime, so they share identical layout, size, alignment, and niches. The
                // field checks in `transform_mut()` prove covariance, and `transmute` moves
                // ownership once without running `Self`'s destructor.
                unsafe { ::core::mem::transmute::<Self, Self::Output>(self) }
            }
            #[inline]
            unsafe fn make(from: Self::Output) -> Self {
                // SAFETY: `Self::Output` and `Self` are the same nominal type differing only in
                // lifetime, so they share identical layout, size, alignment, and niches.
                // `transmute` moves ownership once without double-dropping `from`, and the
                // caller's `Yokeable::make` safety contract guarantees the returned `Self` is
                // destroyed before any data borrowed by `from` is destroyed.
                unsafe { ::core::mem::transmute::<Self::Output, Self>(from) }
            }
            #[inline]
            fn transform_mut<F>(&#yoke_lt mut self, f: F)
            where
                F: 'static + for<#bound_lt> FnOnce(&#bound_lt mut Self::Output) {
                // These are just type asserts, we don't need to run them
                if false {
                    #[allow(dead_code)]
                    fn __yoke_derive_require_yokeable<
                        #yoke_lt: #yoke_lt,
                        T: yoke::Yokeable<#yoke_lt>,
                        U,
                    >(
                        _static: *const &#yoke_lt mut T,
                        _output: *const &#yoke_lt mut U,
                        _prove_subtype: fn(*const &#yoke_lt T::Output) -> *const &#yoke_lt U,
                    ) {}
                    #[allow(dead_code)]
                    fn __yoke_derive_require_static<
                        #yoke_lt: #yoke_lt,
                        T: 'static,
                    >(
                        _static: *const &#yoke_lt mut T,
                        _output: *const &#yoke_lt mut T,
                    ) {}

                    let _ = |#self_ident: &#yoke_lt mut Self,
                             #output_ident: &#yoke_lt mut Self::Output| {
                        match *#self_ident {
                            #field_checks
                        }
                    };
                }
                // SAFETY: `self` is a valid, aligned, exclusive reference to an initialized
                // `Self`, which shares identical layout with `Self::Output` and is covariant by
                // the checks above. `self` is not accessed again after reborrowing `y`, and
                // `F: 'static + for<'b> FnOnce(&'b mut Self::Output)` prevents `f` from storing
                // references shorter than `#yoke_lt`, so `*self` remains a valid `Self` on return
                // or unwind.
                let y = unsafe { &mut *(self as *mut Self as *mut Self::Output) };
                f(y)
            }
        }
    }
}

/// Regression tests for `#[yoke(prove_covariance_manually)]` soundness checks.
///
/// Invariant `Cell` inside a derived zero-lifetime `Yokeable` wrapper (GHSA-7h76-qh3x-xmgv):
/// ```rust,compile_fail
/// use core::cell::Cell;
/// use yoke::Yokeable;
///
/// #[derive(Yokeable)]
/// struct W<T>(T);
///
/// #[derive(Yokeable)]
/// #[yoke(prove_covariance_manually)]
/// struct S<'a>(W<Cell<&'a str>>);
/// ```
///
/// Invariant `Cell` inside `Vec`:
/// ```rust,compile_fail
/// use core::cell::Cell;
/// use yoke::Yokeable;
///
/// #[derive(Yokeable)]
/// #[yoke(prove_covariance_manually)]
/// struct S<'a>(Vec<Cell<&'a str>>);
/// ```
///
/// Invariant `Cell` inside `PhantomData`:
/// ```rust,compile_fail
/// use core::cell::Cell;
/// use core::marker::PhantomData;
/// use yoke::Yokeable;
///
/// #[derive(Yokeable)]
/// #[yoke(prove_covariance_manually)]
/// struct S<'a>(PhantomData<Cell<&'a str>>);
/// ```
///
/// Invariant lifetime in a generic parameter of a `Yokeable` type:
/// ```rust,compile_fail
/// use yoke::Yokeable;
///
/// #[derive(Yokeable)]
/// struct Invariant<'a, T>(&'a mut T);
///
/// #[derive(Yokeable)]
/// #[yoke(prove_covariance_manually)]
/// struct S<'a>(Invariant<'a, &'a str>);
/// ```
///
/// Contravariant function pointer inside a derived zero-lifetime `Yokeable` wrapper:
/// ```rust,compile_fail
/// use yoke::Yokeable;
///
/// #[derive(Yokeable)]
/// struct W<T>(T);
///
/// #[derive(Yokeable)]
/// #[yoke(prove_covariance_manually)]
/// struct S<'a>(W<fn(&'a str)>);
/// ```
///
/// Contravariant function pointer inside `Vec`:
/// ```rust,compile_fail
/// use yoke::Yokeable;
///
/// #[derive(Yokeable)]
/// #[yoke(prove_covariance_manually)]
/// struct S<'a>(Vec<fn(&'a str)>);
/// ```
///
/// Contravariant function pointer inside `PhantomData`:
/// ```rust,compile_fail
/// use core::marker::PhantomData;
/// use yoke::Yokeable;
///
/// #[derive(Yokeable)]
/// #[yoke(prove_covariance_manually)]
/// struct S<'a>(PhantomData<fn(&'a str)>);
/// ```
///
/// Multi-variant enum with one non-covariant variant:
/// ```rust,compile_fail
/// use core::cell::Cell;
/// use yoke::Yokeable;
///
/// #[derive(Yokeable)]
/// struct W<T>(T);
///
/// #[derive(Yokeable)]
/// #[yoke(prove_covariance_manually)]
/// enum E<'a> {
///     Good(&'a str),
///     Bad(W<Cell<&'a str>>),
/// }
/// ```
///
/// Generic struct with `uses_ty && uses_lt` instantiated with a concrete type:
/// ```rust,compile_fail
/// use core::cell::Cell;
/// use yoke::{Yoke, Yokeable};
///
/// #[derive(Yokeable)]
/// struct W<T>(T);
///
/// #[derive(Yokeable)]
/// #[yoke(prove_covariance_manually)]
/// struct S<'a, T>(W<Cell<&'a T>>);
///
/// fn check(_: Yoke<S<'static, u8>, Box<[u8]>>) {}
/// ```
///
/// Contravariant function pointer hidden behind a type macro (`!uses_lt` check):
/// ```rust,compile_fail
/// use yoke::Yokeable;
///
/// macro_rules! id {
///     ($t:ty) => {
///         $t
///     };
/// }
///
/// #[derive(Yokeable)]
/// #[yoke(prove_covariance_manually)]
/// struct S<'a>(id!(fn(&'a str)));
/// ```
///
/// Call-site constants named `__binding_0` or `__output_0` do not shadow generated bindings:
/// ```rust
/// use yoke::Yokeable;
///
/// #[allow(non_upper_case_globals)]
/// const __binding_0: u32 = 0;
/// #[allow(non_upper_case_globals)]
/// const __output_0: u32 = 0;
///
/// #[derive(Yokeable)]
/// #[yoke(prove_covariance_manually)]
/// struct S<'a>(&'a str);
/// ```
const _: () = ();
