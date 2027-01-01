//! Pure strict repository identity and raw Git configuration proof.
//! Extracted from author discovery; no I/O, host selection, or origin authority.

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Repository {
    pub(crate) host: String,
    pub(crate) owner: String,
    pub(crate) name: String,
}

fn safe_text(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(
                    byte,
                    b'-' | b'_' | b'.' | b':' | b'/' | b'@' | b'[' | b']' | b'+'
                )
        })
}

pub(crate) fn safe_config_text(value: &str) -> bool {
    safe_text(value)
        // Check structural path segments before insteadOf can remove them. Both
        // URL paths and shorthand prefixes use slash/colon boundaries; a partial
        // safe prefix such as https://github.com/ or gh: remains usable.
        && !value.split(['/', ':']).any(|part| matches!(part, "." | ".."))
        && !value.split_once("://").is_some_and(|(scheme, rest)| {
            let authority = rest.split('/').next().unwrap_or_default();
            authority.contains('@')
                && !(scheme.eq_ignore_ascii_case("ssh")
                    && authority.strip_prefix("git@").is_some_and(|host| !host.contains('@')))
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConfigError {
    Framing,
    Unsafe,
}

/// Same proof as author discovery's original Boolean helper, with typed failure
/// and a missing-origin observation for callers that must distinguish omission.
/// Every matching rewrite record is checked, even when no origin was declared.
pub(crate) fn config_has_origin(output: &[u8]) -> Result<bool, ConfigError> {
    let output = output.strip_suffix(&[0]).ok_or(ConfigError::Framing)?;
    let mut urls = 0;
    for record in output.split(|byte| *byte == 0) {
        let record = std::str::from_utf8(record).map_err(|_| ConfigError::Framing)?;
        let (key, value) = record.split_once('\n').ok_or(ConfigError::Framing)?;
        if !safe_text(key) || !safe_config_text(value) {
            return Err(ConfigError::Unsafe);
        }
        if key == "remote.origin.url" {
            urls += 1;
        } else if key
            .strip_prefix("url.")
            .and_then(|key| key.strip_suffix(".insteadof"))
            .is_none_or(|base| !safe_config_text(base))
        {
            return Err(ConfigError::Unsafe);
        }
    }
    Ok(urls > 0)
}

/// Git's effective URL output has no NUL mode. First inspect every raw URL and
/// every active insteadOf key/value using NUL framing. Reject the whole context
/// on unsafe data, rather than splitting one newline-containing URL into two
/// apparently valid URLs or dropping a bad URL from an otherwise good set.
pub(crate) fn safe_config(output: &[u8]) -> bool {
    config_has_origin(output) == Ok(true)
}

pub(crate) fn valid_host(host: &str) -> bool {
    let (hostname, port) = if let Some(rest) = host.strip_prefix('[') {
        let Some((address, suffix)) = rest.split_once(']') else {
            return false;
        };
        if address.parse::<std::net::Ipv6Addr>().is_err() {
            return false;
        }
        if suffix.is_empty() {
            return true;
        }
        let Some(port) = suffix.strip_prefix(':') else {
            return false;
        };
        (None, Some(port))
    } else {
        let (hostname, port) = host
            .split_once(':')
            .map_or((host, None), |(name, port)| (name, Some(port)));
        (Some(hostname), port)
    };
    if hostname.is_some_and(|host| {
        host.is_empty()
            || !host.split('.').all(|label| {
                !label.is_empty()
                    && label.starts_with(|c: char| c.is_ascii_alphanumeric())
                    && label.ends_with(|c: char| c.is_ascii_alphanumeric())
                    && label
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            })
    }) {
        return false;
    }
    port.is_none_or(|port| {
        !port.is_empty()
            && port.bytes().all(|byte| byte.is_ascii_digit())
            && port.parse::<u16>().is_ok_and(|port| port != 0)
    })
}

pub(crate) fn parse_url(url: &str) -> Option<Repository> {
    if !safe_text(url) {
        return None;
    }
    let (host, path) = if let Some(rest) = url.strip_prefix("https://") {
        let (host, path) = rest.split_once('/')?;
        // No credentials, even an empty username/password.
        if host.contains('@') {
            return None;
        }
        (host, path)
    } else if let Some(rest) = url.strip_prefix("ssh://") {
        let (authority, path) = rest.split_once('/')?;
        (authority.strip_prefix("git@").unwrap_or(authority), path)
    } else {
        let rest = url.strip_prefix("git@")?;
        let (host, path) = rest.split_once(':')?;
        (host, path)
    };
    if !valid_host(host) {
        return None;
    }
    let (owner, name) = path.split_once('/')?;
    let name = name.strip_suffix(".git").unwrap_or(name);
    if owner.is_empty()
        || !owner
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        || name.is_empty()
        || matches!(name, "." | "..")
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    {
        return None;
    }
    Some(Repository {
        host: host.to_ascii_lowercase(),
        owner: owner.to_ascii_lowercase(),
        name: name.to_ascii_lowercase(),
    })
}
