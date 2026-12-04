use ratatui::style::Modifier;
use ratatui::text::Line;

pub fn version(crate_version: &str) -> String {
    match crate_version {
        "0.0.0" => "dev".to_string(),
        released => format!("v{released}"),
    }
}

pub fn fitted(hint: Option<String>, version: String, room: usize) -> Vec<Line<'static>> {
    let version = Line::styled(format!(" {version} "), Modifier::DIM).right_aligned();
    let hint = hint.map(|hint| Line::styled(format!(" {hint} "), Modifier::DIM).left_aligned());
    match hint {
        Some(hint) if hint.width() + version.width() <= room => vec![hint, version],
        _ if version.width() <= room => vec![version],
        _ => Vec::new(),
    }
}
