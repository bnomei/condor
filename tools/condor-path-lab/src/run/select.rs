//! Flexible level and agent selectors for headless `--run`.
//!
//! Parses CLI `--level` / `--agent` specs (indices, ranges, identifiers, globs,
//! iid prefixes) into concrete level indices and Agent iids against a loaded
//! [`WorldSession`](crate::document::WorldSession). Failures are typed
//! [`SelectError`]s for the run driver.

use std::collections::BTreeSet;

use crate::document::LevelHandle;

/// Error while resolving a level or agent selector against a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectError(pub String);

impl std::fmt::Display for SelectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SelectError {}

/// One atomic level-selection token (before multi-token expansion).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LevelToken {
    /// Every level in world order.
    All,
    /// Zero-based index into the session level list.
    Index(usize),
    /// Inclusive index range `[start, end]`.
    IndexRange { start: usize, end: usize },
    /// Exact LDtk level `identifier`.
    Identifier(String),
    /// Glob against level `identifier` (`*` = any substring of chars).
    IdentifierGlob(String),
    /// Full level iid or unique prefix (dashes optional, case-insensitive).
    IidOrPrefix(String),
}

/// Parse a level selector string into tokens.
///
/// Accepts comma-separated tokens. Supported forms:
/// - `all` / `*`
/// - index `0`, `3`
/// - ranges `0-3`, `0..3`, `0..=3` (all inclusive)
/// - identifier exact match
/// - identifier glob containing `*`
/// - level iid or unique iid prefix
pub fn parse_level_selector(raw: &str) -> Result<Vec<LevelToken>, SelectError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(SelectError("empty level selector".into()));
    }
    let mut tokens = Vec::new();
    for part in trimmed.split(',') {
        let part = part.trim();
        if part.is_empty() {
            return Err(SelectError("empty token in level selector".into()));
        }
        tokens.push(parse_level_token(part)?);
    }
    Ok(tokens)
}

fn parse_level_token(part: &str) -> Result<LevelToken, SelectError> {
    let lower = part.to_ascii_lowercase();
    if lower == "all" || part == "*" {
        return Ok(LevelToken::All);
    }

    if let Some((start, end)) = parse_index_range(part) {
        if start > end {
            return Err(SelectError(format!(
                "level range start {start} is after end {end}"
            )));
        }
        return Ok(LevelToken::IndexRange { start, end });
    }

    if let Ok(index) = part.parse::<usize>() {
        return Ok(LevelToken::Index(index));
    }

    if part.contains('*') {
        return Ok(LevelToken::IdentifierGlob(part.to_string()));
    }

    if looks_like_iid_selector(part) {
        return Ok(LevelToken::IidOrPrefix(part.to_string()));
    }

    Ok(LevelToken::Identifier(part.to_string()))
}

/// Inclusive ranges: `N-M`, `N..M`, `N..=M` when both ends are decimal indices.
fn parse_index_range(part: &str) -> Option<(usize, usize)> {
    for sep in ["..=", "..", "-"] {
        if let Some((a, b)) = part.split_once(sep) {
            let a = a.trim();
            let b = b.trim();
            // Reject identifier-looking tokens that only happen to contain `-`
            // (e.g. `open-64-g0`) unless both sides are pure decimal indices.
            if a.chars().all(|c| c.is_ascii_digit())
                && !a.is_empty()
                && b.chars().all(|c| c.is_ascii_digit())
                && !b.is_empty()
            {
                let start = a.parse().ok()?;
                let end = b.parse().ok()?;
                return Some((start, end));
            }
            // For `N-M` only, stop trying other seps after a failed split that
            // looked like a range attempt with non-numeric sides when sep is `..`.
            if sep != "-" {
                return None;
            }
        }
    }
    None
}

fn looks_like_iid_selector(part: &str) -> bool {
    let compact: String = part.chars().filter(|c| *c != '-').collect();
    if compact.len() < 4 {
        return false;
    }
    compact.chars().all(|c| c.is_ascii_hexdigit())
}

/// Resolve level tokens to unique indices in world order.
pub fn resolve_level_indices(
    levels: &[LevelHandle],
    tokens: &[LevelToken],
) -> Result<Vec<usize>, SelectError> {
    if levels.is_empty() {
        return Err(SelectError("project has no levels".into()));
    }
    let mut chosen: BTreeSet<usize> = BTreeSet::new();
    for token in tokens {
        match token {
            LevelToken::All => {
                chosen.extend(0..levels.len());
            }
            LevelToken::Index(index) => {
                if *index >= levels.len() {
                    return Err(SelectError(format!(
                        "level index {index} out of range (0..{})",
                        levels.len()
                    )));
                }
                chosen.insert(*index);
            }
            LevelToken::IndexRange { start, end } => {
                if *start >= levels.len() || *end >= levels.len() {
                    return Err(SelectError(format!(
                        "level range {start}-{end} out of range (0..{})",
                        levels.len()
                    )));
                }
                chosen.extend(*start..=*end);
            }
            LevelToken::Identifier(name) => {
                let matches: Vec<usize> = levels
                    .iter()
                    .enumerate()
                    .filter(|(_, level)| level.identifier == *name)
                    .map(|(i, _)| i)
                    .collect();
                if matches.is_empty() {
                    // Unique identifier prefix fallback.
                    let prefix_matches: Vec<usize> = levels
                        .iter()
                        .enumerate()
                        .filter(|(_, level)| level.identifier.starts_with(name.as_str()))
                        .map(|(i, _)| i)
                        .collect();
                    match prefix_matches.as_slice() {
                        [only] => {
                            chosen.insert(*only);
                        }
                        [] => {
                            return Err(SelectError(format!("no level with identifier `{name}`")));
                        }
                        many => {
                            let names: Vec<_> = many
                                .iter()
                                .map(|i| levels[*i].identifier.as_str())
                                .collect();
                            return Err(SelectError(format!(
                                "level identifier prefix `{name}` is ambiguous: {}",
                                names.join(", ")
                            )));
                        }
                    }
                } else {
                    chosen.extend(matches);
                }
            }
            LevelToken::IdentifierGlob(pattern) => {
                let matches: Vec<usize> = levels
                    .iter()
                    .enumerate()
                    .filter(|(_, level)| glob_match(pattern, &level.identifier))
                    .map(|(i, _)| i)
                    .collect();
                if matches.is_empty() {
                    return Err(SelectError(format!(
                        "no level identifier matches glob `{pattern}`"
                    )));
                }
                chosen.extend(matches);
            }
            LevelToken::IidOrPrefix(spec) => {
                let index = resolve_unique_iid_prefix(
                    levels.iter().map(|level| level.iid.as_str()),
                    spec,
                    "level",
                )?;
                chosen.insert(index);
            }
        }
    }
    if chosen.is_empty() {
        return Err(SelectError("level selector matched no levels".into()));
    }
    Ok(chosen.into_iter().collect())
}

/// Resolve agent iid specs (full or unique prefixes) against candidate iids.
///
/// Specs may be comma-separated in each entry; each resolves to exactly one agent.
/// Empty `specs` means all candidates.
pub fn resolve_agent_iids(
    candidates: &[String],
    specs: &[String],
) -> Result<Option<BTreeSet<String>>, SelectError> {
    if specs.is_empty() {
        return Ok(None);
    }
    if candidates.is_empty() {
        return Err(SelectError(
            "agent filter requested but level has no Agent entities".into(),
        ));
    }
    let mut expanded = Vec::new();
    for raw in specs {
        for part in raw.split(',') {
            let part = part.trim();
            if part.is_empty() {
                return Err(SelectError("empty token in agent selector".into()));
            }
            expanded.push(part.to_string());
        }
    }
    let mut out = BTreeSet::new();
    for spec in expanded {
        let index =
            resolve_unique_iid_prefix(candidates.iter().map(String::as_str), &spec, "agent")?;
        out.insert(candidates[index].clone());
    }
    Ok(Some(out))
}

/// Resolve `spec` to a unique index among `candidates` via full iid or prefix.
///
/// Matching ignores case and dashes (git-style short hashes).
pub fn resolve_unique_iid_prefix<'a, I>(
    candidates: I,
    spec: &str,
    kind: &str,
) -> Result<usize, SelectError>
where
    I: IntoIterator<Item = &'a str>,
{
    let needle = normalize_iid(spec);
    if needle.is_empty() {
        return Err(SelectError(format!("empty {kind} iid selector")));
    }
    let list: Vec<(usize, String)> = candidates
        .into_iter()
        .enumerate()
        .map(|(i, iid)| (i, normalize_iid(iid)))
        .collect();

    let exact: Vec<usize> = list
        .iter()
        .filter(|(_, n)| *n == needle)
        .map(|(i, _)| *i)
        .collect();
    if exact.len() == 1 {
        return Ok(exact[0]);
    }
    if exact.len() > 1 {
        return Err(SelectError(format!(
            "{kind} iid `{spec}` matches multiple entities"
        )));
    }

    let prefix: Vec<usize> = list
        .iter()
        .filter(|(_, n)| n.starts_with(&needle))
        .map(|(i, _)| *i)
        .collect();
    match prefix.as_slice() {
        [only] => Ok(*only),
        [] => Err(SelectError(format!(
            "no {kind} iid matches `{spec}` (tried full and unique prefix)"
        ))),
        many => Err(SelectError(format!(
            "{kind} iid prefix `{spec}` is ambiguous ({n} matches); use a longer prefix",
            n = many.len()
        ))),
    }
}

fn normalize_iid(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '-')
        .flat_map(|c| c.to_lowercase())
        .collect()
}

/// Simple glob: `*` matches any sequence; other characters are literal.
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let mut pats: Vec<&str> = pattern.split('*').collect();
    if pats.is_empty() {
        return text.is_empty();
    }
    // Pattern without `*` — exact.
    if !pattern.contains('*') {
        return pattern == text;
    }
    let starts_with_star = pattern.starts_with('*');
    let ends_with_star = pattern.ends_with('*');

    // Collapse empty segments from leading/trailing stars.
    if pats.first() == Some(&"") {
        pats.remove(0);
    }
    if pats.last() == Some(&"") {
        pats.pop();
    }

    if pats.is_empty() {
        // pattern was only stars
        return true;
    }

    let mut rest = text;
    for (i, seg) in pats.iter().enumerate() {
        if i == 0 && !starts_with_star {
            if !rest.starts_with(seg) {
                return false;
            }
            rest = &rest[seg.len()..];
            continue;
        }
        if i + 1 == pats.len() && !ends_with_star {
            if !rest.ends_with(seg) {
                return false;
            }
            // Ensure the last segment can still be found after previous consumption.
            let head_len = rest.len().saturating_sub(seg.len());
            if !rest[..head_len].contains(*seg) && rest != *seg && !rest.ends_with(seg) {
                // ends_with already checked
            }
            // Find last occurrence that allows exact end.
            if let Some(pos) = rest.rfind(seg) {
                if pos + seg.len() != rest.len() {
                    return false;
                }
                return true;
            }
            return false;
        }
        if let Some(pos) = rest.find(seg) {
            rest = &rest[pos + seg.len()..];
        } else {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::LevelStorage;

    fn handle(identifier: &str, iid: &str) -> LevelHandle {
        LevelHandle {
            identifier: identifier.into(),
            iid: iid.into(),
            uid: 0,
            storage: LevelStorage::Embedded,
            root_pointer: "/levels/0".into(),
        }
    }

    #[test]
    fn parses_level_tokens() {
        let tokens = parse_level_selector("all,0,1-3,open-64-g0,aa-*,f42b048c").unwrap();
        assert_eq!(tokens[0], LevelToken::All);
        assert_eq!(tokens[1], LevelToken::Index(0));
        assert_eq!(tokens[2], LevelToken::IndexRange { start: 1, end: 3 });
        assert_eq!(tokens[3], LevelToken::Identifier("open-64-g0".into()));
        assert_eq!(tokens[4], LevelToken::IdentifierGlob("aa-*".into()));
        assert_eq!(tokens[5], LevelToken::IidOrPrefix("f42b048c".into()));
    }

    #[test]
    fn index_range_does_not_eat_hyphenated_identifiers() {
        let tokens = parse_level_selector("open-64-g0").unwrap();
        assert_eq!(tokens, vec![LevelToken::Identifier("open-64-g0".into())]);
    }

    #[test]
    fn resolves_range_and_glob() {
        let levels = vec![
            handle("open-a", "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"),
            handle("open-b", "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"),
            handle("wall-a", "cccccccc-cccc-cccc-cccc-cccccccccccc"),
        ];
        let tokens = parse_level_selector("0-1,wall-*").unwrap();
        let idx = resolve_level_indices(&levels, &tokens).unwrap();
        assert_eq!(idx, vec![0, 1, 2]);
    }

    #[test]
    fn agent_prefix_unique() {
        let agents = vec![
            "426d53cb-1b96-403b-acc6-6ca58cb04a66".into(),
            "87e8afa9-9414-4bd7-a111-b51c1310637a".into(),
        ];
        let set = resolve_agent_iids(&agents, &["426d53cb".into()])
            .unwrap()
            .unwrap();
        assert_eq!(set.len(), 1);
        assert!(set.contains(&agents[0]));
    }

    #[test]
    fn agent_prefix_ambiguous() {
        let agents = vec![
            "aaaaaaaa-1111-1111-1111-111111111111".into(),
            "aaaaaaaa-2222-2222-2222-222222222222".into(),
        ];
        let err = resolve_agent_iids(&agents, &["aaaaaaaa".into()]).unwrap_err();
        assert!(err.0.contains("ambiguous"));
    }

    #[test]
    fn glob_basics() {
        assert!(glob_match("open-*", "open-64-g0"));
        assert!(glob_match("*-g0", "open-64-g0"));
        assert!(glob_match("*64*", "open-64-g0"));
        assert!(!glob_match("wall-*", "open-64-g0"));
    }
}
