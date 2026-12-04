pub(crate) fn resolved_content_type(key: &str) -> &'static str {
    mime_guess::from_path(key)
        .first_raw()
        .unwrap_or("application/octet-stream")
}

#[cfg(test)]
mod tests {
    use super::resolved_content_type;

    #[test]
    fn infers_mime_type_with_a_deterministic_binary_fallback() {
        assert_eq!(resolved_content_type("site/index.html"), "text/html");
        assert_eq!(
            resolved_content_type("site/no-extension"),
            "application/octet-stream"
        );
    }
}
