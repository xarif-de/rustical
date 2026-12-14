use reqwest::Url;

/// Where to send the user after a login: `redirect_uri` as path and query on `host`.
///
/// `None` for a target on another origin, and for a path a browser would read as a
/// scheme-relative URL to another host: `/.//evil.example`, `/a/..//evil.example` or
/// `/./\evil.example` all normalise to `//evil.example`. The fragment is dropped.
#[must_use]
pub fn local_redirect(host: &str, redirect_uri: &str) -> Option<String> {
    let base_url: Url = format!("https://{host}").parse().ok()?;
    let target = base_url.join(redirect_uri).ok()?;
    if target.origin() != base_url.origin() || target.path().starts_with("//") {
        return None;
    }
    Some(target.query().map_or_else(
        || target.path().to_owned(),
        |query| format!("{}?{query}", target.path()),
    ))
}

#[cfg(test)]
mod tests {
    use super::local_redirect;

    #[test]
    fn test_local_redirect_keeps_local_targets() {
        for (redirect_uri, path) in [
            ("/frontend/user", "/frontend/user"),
            (
                "/frontend/user/user/calendar/work",
                "/frontend/user/user/calendar/work",
            ),
            ("/calendar?view=day", "/calendar?view=day"),
            ("/calendar?view=day#today", "/calendar?view=day"),
            ("/calendar#today", "/calendar"),
            ("/a//b", "/a//b"),
            ("/a/../b", "/b"),
            ("frontend", "/frontend"),
            ("https://rustical.example/frontend", "/frontend"),
        ] {
            assert_eq!(
                local_redirect("rustical.example", redirect_uri).as_deref(),
                Some(path),
                "{redirect_uri}"
            );
        }
    }

    #[test]
    fn test_local_redirect_rejects_other_hosts() {
        for redirect_uri in [
            "https://evil.example/x",
            "http://rustical.example/x",
            "https://rustical.example:8443/x",
            "//evil.example/x",
            "///evil.example/x",
            "\\\\evil.example/x",
            "/\\evil.example/x",
            "/.//evil.example/x",
            "/a/..//evil.example/x",
            "/%2e//evil.example/x",
            "/%2E%2E//evil.example/x",
            "/./\\evil.example/x",
            "/.//evil.example/x?a=b",
            "javascript:alert(1)",
            "data:text/html,x",
        ] {
            assert_eq!(
                local_redirect("rustical.example", redirect_uri),
                None,
                "{redirect_uri}"
            );
        }
    }
}
