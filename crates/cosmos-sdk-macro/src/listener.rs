use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{
    Expr, FnArg, ItemFn, Meta, ReturnType, Token, Type, parse::Parser, punctuated::Punctuated,
};

pub(super) fn expand(args: TokenStream, input: TokenStream) -> syn::Result<TokenStream> {
    let function: ItemFn = syn::parse2(input)?;
    let (blocking, priority) = parse_args(args)?;

    if function.sig.asyncness.is_none() {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "an entry listener must be `async`",
        ));
    }

    let types = function
        .sig
        .inputs
        .iter()
        .map(|input| match input {
            FnArg::Typed(typed) => Ok(&*typed.ty),
            FnArg::Receiver(receiver) => Err(syn::Error::new_spanned(
                receiver,
                "an entry listener cannot take `self`",
            )),
        })
        .collect::<syn::Result<Vec<_>>>()?;

    let (entry, event, server) = match types.as_slice() {
        [entry, event] => (entry, event, false),
        [entry, event, _] => (entry, event, true),
        _ => {
            return Err(syn::Error::new_spanned(
                &function.sig.inputs,
                "expected `(entry: Entry, event: &mut Event)` with an optional `server: Server`",
            ));
        }
    };

    let Type::Reference(event) = event else {
        return Err(syn::Error::new_spanned(
            event,
            "the event must be taken as `&mut Event`",
        ));
    };

    if event.mutability.is_none() {
        return Err(syn::Error::new_spanned(
            event,
            "the event must be taken as `&mut Event`",
        ));
    }

    let event = &*event.elem;
    let name = &function.sig.ident;
    let server_ident = format_ident!("{}", if server { "server" } else { "_server" });
    let server_arg = server.then(|| quote!(, #server_ident));

    let set = blocking.then(|| quote!(let _ = event.set(data);));
    let report = match function.sig.output {
        ReturnType::Default => None,
        ReturnType::Type(..) => Some(quote! {
            if let ::std::result::Result::Err(error) = result {
                ::pumpkin_plugin_api::logging::log(
                    ::pumpkin_plugin_api::logging::LogLevel::Error,
                    &::std::format!(
                        "entry listener `{}` failed: {}",
                        ::std::stringify!(#name),
                        error,
                    ),
                );
            }
        }),
    };

    Ok(quote! {
        #function

        const _: () = {
            struct Handler;

            impl ::pumpkin_plugin_api::EventHandler<#event> for Handler {
                async fn handle(
                    &self,
                    #server_ident: ::pumpkin_plugin_api::Server,
                    event: ::pumpkin_plugin_api::EventRef<'_, #event>,
                ) {
                    if !::cosmos_sdk::ipc::is_active(
                        <#entry as ::cosmos_sdk::RegisteredEntry>::KIND,
                    ) {
                        return;
                    }

                    let ::std::result::Result::Ok(mut data) = event.get() else {
                        return;
                    };

                    let result = #name(
                        <#entry as ::std::default::Default>::default(),
                        &mut data
                        #server_arg
                    )
                    .await;

                    #set
                    #report
                }
            }

            ::cosmos_sdk::__private::inventory::submit! {
                ::cosmos_sdk::__private::Listener(|context| {
                    let context = context
                        .downcast_ref::<::pumpkin_plugin_api::Context>()
                        .ok_or_else(|| ::std::string::String::from("not a Pumpkin context"))?;

                    context.register_event_handler::<#event, _>(
                        Handler,
                        ::pumpkin_plugin_api::EventPriority::#priority,
                        #blocking,
                    );

                    ::std::result::Result::Ok(())
                })
            }
        };
    })
}

fn parse_args(args: TokenStream) -> syn::Result<(bool, syn::Ident)> {
    let mut blocking = false;
    let mut priority = format_ident!("Normal");

    for meta in Punctuated::<Meta, Token![,]>::parse_terminated.parse2(args)? {
        match &meta {
            Meta::Path(path) if path.is_ident("blocking") => blocking = true,
            Meta::NameValue(pair) if pair.path.is_ident("priority") => {
                let Expr::Path(path) = &pair.value else {
                    return Err(syn::Error::new_spanned(&pair.value, "expected a priority"));
                };

                priority = path
                    .path
                    .get_ident()
                    .cloned()
                    .ok_or_else(|| syn::Error::new_spanned(path, "expected a priority"))?;
            }
            _ => {
                return Err(syn::Error::new_spanned(
                    meta,
                    "expected `blocking` or `priority = <Priority>`",
                ));
            }
        }
    }

    Ok((blocking, priority))
}

//todo, edit listener to make it works for all the entries (remove fire(), and add a way to let audience and etc... use this as well)
//Eh commencez pas à me demander de faire des coms en anglais là, MOI FRANÇAIS PAS ANGLAIS LÀ!