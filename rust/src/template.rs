use std::collections::BTreeSet;

// Scan literal slices and parameter names separately. Values are never parsed as markup.
fn expand<'a, 'b>(
    mut text: &'a str,
    mut out: impl FnMut(&str),
    mut parameter: impl FnMut(&'a str) -> Option<&'b str>,
) -> Option<()> {
    while let Some(i) = text.find(['{', '}']) {
        out(&text[..i]);
        text = &text[i..];
        if text.starts_with("{{") || text.starts_with("}}") {
            out(&text[..1]);
            text = &text[2..];
            continue;
        }
        let (name, rest) = text.strip_prefix('{')?.split_once('}')?;
        if name.is_empty() || name.contains('{') {
            return None;
        }
        out(parameter(name)?);
        text = rest;
    }
    out(text);
    Some(())
}

pub(super) fn render(value: &str, source: &str, args: &[(&str, &str)]) -> Option<String> {
    let mut required = BTreeSet::new();
    expand(
        source,
        |_| {},
        |name| {
            required.insert(name);
            Some("")
        },
    )?;
    let mut seen = BTreeSet::new();
    let mut result = String::with_capacity(value.len());
    expand(
        value,
        |s| result.push_str(s),
        |name| {
            seen.insert(name);
            Some(args.iter().find(|(k, _)| *k == name)?.1)
        },
    )?;
    (seen == required).then_some(result)
}
