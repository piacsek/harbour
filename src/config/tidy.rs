use std::time::Duration;

use toml::{Spanned, Value};

use super::{HOUR, Reader, Refusal};

const TIDY: &str = "expected a whole number of hours above 0, as \"6h\", or \"off\"";

impl Reader<'_> {
    pub(super) fn tidy(
        &self,
        value: Option<Spanned<Value>>,
    ) -> Result<Option<Option<Duration>>, Refusal> {
        let Some(value) = value else {
            return Ok(None);
        };
        let parsed = match value.get_ref() {
            Value::String(text) => parse_tidy(text),
            _ => Err(TIDY.to_string()),
        };
        parsed
            .map(Some)
            .map_err(|what| self.refusal(&value.span(), "tidy_after", &what))
    }
}

pub(super) fn parse_tidy(text: &str) -> Result<Option<Duration>, String> {
    if text == "off" {
        return Ok(None);
    }
    let hours = text
        .strip_suffix('h')
        .filter(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|digits| digits.parse::<u32>().ok())
        .filter(|hours| *hours > 0)
        .ok_or_else(|| TIDY.to_string())?;
    Ok(Some(Duration::from_secs(u64::from(hours) * HOUR)))
}
