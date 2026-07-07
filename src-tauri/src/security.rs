const REDACTED: &str = "[REDACTED]";

pub fn redact_sensitive(input: &str) -> String {
    let mut redacted = input
        .lines()
        .map(redact_line)
        .collect::<Vec<_>>()
        .join("\n");

    if input.ends_with('\n') {
        redacted.push('\n');
    }

    redacted
}

pub fn has_sensitive_value(input: &str) -> bool {
    redact_sensitive(input) != input
}

fn redact_line(line: &str) -> String {
    if !line_may_contain_secret(line) {
        return line.to_string();
    }

    let mut result = Vec::new();
    let mut redact_next = false;

    for token in line.split_whitespace() {
        let lower = token.to_lowercase();

        if redact_next {
            if lower == "bearer" || lower == "basic" {
                result.push(token.to_string());
                redact_next = true;
                continue;
            }

            result.push(REDACTED.to_string());
            redact_next = false;
            continue;
        }

        if lower == "bearer" || lower == "basic" {
            result.push(token.to_string());
            redact_next = true;
            continue;
        }

        if let Some(redacted) = redact_key_value_token(token) {
            result.push(redacted);
            if has_empty_sensitive_value(token) {
                redact_next = true;
            }
        } else {
            result.push(token.to_string());
        }
    }

    result.join(" ")
}

fn has_empty_sensitive_value(token: &str) -> bool {
    let Some(delimiter_index) = token.find('=').or_else(|| token.find(':')) else {
        return false;
    };
    let (key, rest) = token.split_at(delimiter_index);

    is_sensitive_key(key) && rest.get(1..).unwrap_or_default().is_empty()
}

fn line_may_contain_secret(line: &str) -> bool {
    let lower = line.to_lowercase();

    [
        "password",
        "passwd",
        "pwd",
        "token",
        "secret",
        "api_key",
        "apikey",
        "access_key",
        "private_key",
        "authorization",
        "bearer",
        "basic",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
}

fn redact_key_value_token(token: &str) -> Option<String> {
    let delimiter_index = token.find('=').or_else(|| token.find(':'))?;
    let (key, rest) = token.split_at(delimiter_index);

    if !is_sensitive_key(key) {
        return None;
    }

    let delimiter = rest.chars().next().unwrap_or('=');
    let suffix = trailing_punctuation(rest.get(1..).unwrap_or_default());

    Some(format!("{key}{delimiter}{REDACTED}{suffix}"))
}

fn trailing_punctuation(value: &str) -> &str {
    if value.ends_with(',') {
        ","
    } else if value.ends_with(';') {
        ";"
    } else {
        ""
    }
}

fn is_sensitive_key(key: &str) -> bool {
    matches!(
        key.to_lowercase().as_str(),
        "password"
            | "passwd"
            | "pwd"
            | "token"
            | "secret"
            | "api_key"
            | "apikey"
            | "access_key"
            | "private_key"
            | "authorization"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_common_key_value_tokens() {
        let text = "password=hunter2 token:abc api_key=xyz, ok=true";

        assert_eq!(
            redact_sensitive(text),
            "password=[REDACTED] token:[REDACTED] api_key=[REDACTED], ok=true"
        );
    }

    #[test]
    fn redacts_authorization_bearer_value() {
        let text = "Authorization: Bearer abc.def.ghi";

        assert_eq!(
            redact_sensitive(text),
            "Authorization:[REDACTED] Bearer [REDACTED]"
        );
    }

    #[test]
    fn redacts_key_value_split_by_space() {
        let text = "token: abc123";

        assert_eq!(redact_sensitive(text), "token:[REDACTED] [REDACTED]");
    }
}
