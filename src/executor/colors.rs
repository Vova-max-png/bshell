pub const YELLOW: &str = "\x1b[33m";
pub const GRAY: &str = "\x1b[90m";
pub const RESET: &str = "\x1b[0m";
pub const RED: &str = "\x1b[31m";

pub fn get_color_by_extension(path: &std::path::Path) -> (&str, &str) {
    let extension = path.extension()
    .and_then(|ext| ext.to_str())
    .unwrap_or("");
    let (color, description) = match extension {
        "rs" => (RED, "(Rust)"),
        "md" | "txt" | "json" | "yml" | "yaml" => (GRAY, ""),
        _ => ("", "")
    };

    (color, description)
}