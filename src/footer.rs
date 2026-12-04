use ratatui::style::{Color, Modifier};
use ratatui::text::Line;

pub fn version(crate_version: &str) -> String {
    match crate_version {
        "0.0.0" => "dev".to_string(),
        released => format!("v{released}"),
    }
}

pub fn fitted(
    hint: Option<String>,
    version: String,
    newer: bool,
    accent: Color,
    room: usize,
) -> Vec<Line<'static>> {
    let versions = if newer {
        vec![
            Line::styled(format!(" {version} \u{2191} "), accent),
            Line::styled(" \u{2191} ", accent),
        ]
    } else {
        vec![Line::styled(format!(" {version} "), Modifier::DIM)]
    };
    let hint = hint.map(|hint| Line::styled(format!(" {hint} "), Modifier::DIM).left_aligned());
    let whole = versions[0].width();
    let Some(version) = versions.into_iter().find(|version| version.width() <= room) else {
        return Vec::new();
    };
    match hint {
        Some(hint) if hint.width() + whole <= room => vec![hint, version.right_aligned()],
        _ => vec![version.right_aligned()],
    }
}
