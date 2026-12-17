//! Per-message fallback: live overrides, embedded locale, then caller's text.
mod catalog;
mod template;

use catalog::{Catalog, parse};
use shared_yaml::{Change, Subscription};
use std::{
    path::Path,
    sync::{Arc, RwLock},
};

/// Notifications run on the SharedYAML worker. Dispatch UI work to the main thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Updated,
    Invalid,
    Stopped,
}

#[derive(Default)]
pub struct I18n {
    language: Option<String>,
    embedded: Catalog,
    external: Arc<RwLock<Catalog>>,
    watcher: Option<Subscription>,
}

fn normalize(tag: &str) -> String {
    tag.split(['.', '@'])
        .next()
        .unwrap_or("")
        .replace('_', "-")
        .to_ascii_lowercase()
}

impl I18n {
    /// Use the primary OS language. An unsupported language keeps the source text.
    pub fn system(languages: &[(&str, &str)]) -> Result<Self, String> {
        Self::new(&sys_locale::get_locale().unwrap_or_default(), languages)
    }

    /// Match an exact tag, then its parents, then an unambiguous regional variant.
    pub fn new(locale: &str, languages: &[(&str, &str)]) -> Result<Self, String> {
        let mut tag = normalize(locale);
        let mut options = Vec::new();
        for &(name, yaml) in languages {
            let id = normalize(name);
            if id.is_empty() || options.iter().any(|(n, _, _)| n == &id) {
                return Err(format!("Invalid or duplicate locale: {name}"));
            }
            options.push((id, name, yaml));
        }
        let selected = loop {
            if let Some(entry) = options.iter().find(|(id, _, _)| *id == tag) {
                break Some(entry);
            }
            if let Some(i) = tag.rfind('-') {
                tag.truncate(i);
                continue;
            }
            // Do not guess a Chinese script from a different region.
            if tag == "zh" || tag.is_empty() {
                break None;
            }
            let mut variants = options
                .iter()
                .filter(|(id, _, _)| id.split('-').next() == Some(&tag));
            let first = variants.next();
            break if variants.next().is_none() {
                first
            } else {
                None
            };
        };
        let Some((_, name, yaml)) = selected else {
            return Ok(Self::default());
        };
        let embedded = parse(yaml_serde::from_str(yaml).map_err(|e| format!("{name}: {e}"))?)
            .map_err(|e| format!("{name}: {e}"))?;
        Ok(Self {
            language: Some(name.to_string()),
            embedded,
            ..Self::default()
        })
    }
    pub fn language(&self) -> Option<&str> {
        self.language.as_deref()
    }

    /// Attach one read-only override file. The parent directory must exist.
    /// Blank/invalid documents keep the last valid translations. Use {} to reset.
    pub fn watch(
        &mut self,
        path: impl AsRef<Path>,
        mut notify: impl FnMut(Event) + Send + 'static,
    ) -> Result<(), shared_yaml::Error> {
        let reader = shared_yaml::open(path)?;
        let initial = reader
            .read()
            .ok()
            .flatten()
            .and_then(|text| yaml_serde::from_str(&text).ok())
            .and_then(|v| parse(v).ok())
            .unwrap_or_default();
        let state = Arc::new(RwLock::new(initial));
        let external = state.clone();
        let subscription = reader.watch(&[], move |event| {
            let value = match event {
                Change::Snapshot(value) | Change::Changed { current: value, .. } => value,
                Change::Invalidated(_) => return notify(Event::Invalid),
                Change::Stopped(_) => return notify(Event::Stopped),
            };
            let Ok(next) = value.map(parse).transpose() else {
                return notify(Event::Invalid);
            };
            let next = next.unwrap_or_default();
            let mut current = state.write().unwrap();
            if *current != next {
                *current = next;
                drop(current);
                notify(Event::Updated);
            }
        })?;
        self.watcher = Some(subscription);
        self.external = external;
        Ok(())
    }
    pub fn scope<'a>(&'a self, name: &'a str) -> Scope<'a> {
        Scope { lang: self, name }
    }
    pub fn text(&self, source: &str) -> String {
        self.scope("").text(source)
    }
    pub fn key(&self, key: &str, source: &str) -> String {
        self.scope("").key(key, source)
    }
    pub fn format(&self, key: &str, source: &str, args: &[(&str, &str)]) -> String {
        self.scope("").format(key, source, args)
    }
}

/// A live view. Returned strings remain valid across reloads.
#[derive(Clone, Copy)]
pub struct Scope<'a> {
    lang: &'a I18n,
    name: &'a str,
}
impl Scope<'_> {
    pub fn text(&self, source: &str) -> String {
        self.resolve(source, source, None)
    }
    pub fn key(&self, key: &str, source: &str) -> String {
        self.resolve(key, source, None)
    }
    pub fn format(&self, key: &str, source: &str, args: &[(&str, &str)]) -> String {
        self.resolve(key, source, Some(args))
    }

    fn resolve(&self, key: &str, source: &str, args: Option<&[(&str, &str)]>) -> String {
        let path = if self.name.is_empty() {
            std::borrow::Cow::Borrowed(key)
        } else {
            std::borrow::Cow::Owned(format!("{}.{key}", self.name))
        };
        let external = self.lang.external.read().unwrap();
        for table in [&*external, &self.lang.embedded] {
            if let Some(value) = table.get(path.as_ref()) {
                if let Some(args) = args {
                    if let Some(s) = template::render(value, source, args) {
                        return s;
                    }
                } else {
                    return value.clone();
                }
            }
        }
        args.and_then(|a| template::render(source, source, a))
            .unwrap_or_else(|| source.to_owned())
    }
}
