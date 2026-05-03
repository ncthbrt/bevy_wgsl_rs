use proc_macro::TokenStream;
use quote::ToTokens;
use syn::ItemMod;
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;

#[proc_macro_attribute]
pub fn bevy_wgsl(_attr: TokenStream, input: TokenStream) -> TokenStream {
    let mut ast: ItemMod = syn::parse(input).unwrap();
    let ast_span = ast.span();
    if let Some(contents) = ast.content.as_mut() {
        let const_tokens = quote::quote_spanned! { ast_span =>
            #[wgsl_ignore]
            pub const MODULE_PATH: &str = module_path!();
        };
        let module_path_const: syn::ItemConst = syn::parse2(const_tokens).unwrap();
        contents.1.push(syn::Item::Const(module_path_const));
    }

    let attr_tokens = quote::quote_spanned! { ast_span =>
        #[wgsl_rs::wgsl]
    };
    let parsed_attrs =
        syn::parse::Parser::parse2(syn::Attribute::parse_outer, attr_tokens).unwrap();
    ast.attrs.extend(parsed_attrs);
    ast.to_token_stream().into()
}

// Args for both `embed_wgsl_rs_shader!` and `load_wgsl_rs_shader!`. Reused for
// simplicity since both macros currently take the same shape (an app expr +
// a module path). If the two macros diverge in the future, split this into
// dedicated `EmbedArgs` / `LoadArgs` structs.
struct EmbedArgs {
    app: syn::Expr,
    module: syn::Path,
}

impl Parse for EmbedArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let app = input.parse()?;
        input.parse::<syn::Token![,]>()?;
        let module = input.parse()?;
        // Allow an optional trailing comma.
        let _: Option<syn::Token![,]> = input.parse()?;
        Ok(Self { app, module })
    }
}

#[proc_macro]
pub fn embed_wgsl_rs_shader(input: TokenStream) -> TokenStream {
    let EmbedArgs { app, module } = syn::parse_macro_input!(input as EmbedArgs);
    quote::quote! {
        ::bevy_wgsl_rs::embed_wgsl_rs_shader_impl(
            #app,
            &#module::MODULE_PATH,
            &#module::WGSL_MODULE,
        )
    }
    .into()
}

#[proc_macro]
pub fn load_wgsl_rs_shader(input: TokenStream) -> TokenStream {
    let EmbedArgs { app, module } = syn::parse_macro_input!(input as EmbedArgs);
    quote::quote! {
        ::bevy_wgsl_rs::load_wgsl_rs_shader_impl(
            #app,
            &#module::MODULE_PATH,
        )
    }
    .into()
}
