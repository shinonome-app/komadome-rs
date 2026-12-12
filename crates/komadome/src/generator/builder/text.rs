//! Text helpers for the page contexts.

/// Convert newlines to `<br>` (HTML5 style, matching Rails sanitize output).
pub fn nl2br(s: &str) -> String {
    s.replace("\r\n", "<br>").replace('\n', "<br>")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nl2br_replaces_each_kind_of_line_break_once() {
        assert_eq!(nl2br("a\r\nb\nc"), "a<br>b<br>c");
        assert_eq!(nl2br("none"), "none");
    }
}
