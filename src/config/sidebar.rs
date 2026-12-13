use toml::{Spanned, Value};

use super::{Reader, Refusal};
use crate::card::Layout;

const SIDEBAR: &str = "expected \"cards\" or \"compact\"";

impl Reader<'_> {
    pub(super) fn sidebar(&self, value: Option<Spanned<Value>>) -> Result<Option<Layout>, Refusal> {
        let Some(value) = value else {
            return Ok(None);
        };
        match value.get_ref() {
            Value::String(name) if name == "cards" => Ok(Some(Layout::Cards)),
            Value::String(name) if name == "compact" => Ok(Some(Layout::Compact)),
            _ => Err(self.refusal(&value.span(), "sidebar", SIDEBAR)),
        }
    }
}
