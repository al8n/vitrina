//! Debug output (`debug = stdout | stderr | "path"`): prints the emitted expansion, formatted
//! through `prettyplease` when the `debug` feature is enabled and as raw tokens otherwise (§6,
//! F27).

use proc_macro2::TokenStream;

use crate::model::DebugOut;

/// Writes `tokens` to the destination `out` asks for, if any.
pub(super) fn emit(out: Option<&DebugOut>, tokens: &TokenStream) {
  let Some(out) = out else {
    return;
  };
  let formatted = format_tokens(tokens);
  match out {
    DebugOut::Stdout => println!("{formatted}"),
    DebugOut::Stderr => eprintln!("{formatted}"),
    DebugOut::Path(path) => {
      if let Err(err) = std::fs::write(path, formatted) {
        eprintln!("vitrina debug: failed to write {}: {err}", path.display());
      }
    }
  }
}

/// Formats `tokens` through `prettyplease` under the `debug` feature, or as raw token text when
/// the feature is off.
fn format_tokens(tokens: &TokenStream) -> String {
  #[cfg(feature = "debug")]
  {
    if let Ok(file) = syn::parse2::<syn::File>(tokens.clone()) {
      return prettyplease::unparse(&file);
    }
  }
  tokens.to_string()
}
