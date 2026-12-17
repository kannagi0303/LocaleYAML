# LocaleYAML message format

- Use a UTF-8 YAML mapping. Each section is a mapping. Each message is a string. Quote numbers, booleans, and empty strings.
- Arrange sections in screen order. Group messages by page, dialog and visible region. Keep separate entries for repeated labels, even if their translations currently match. No language wrapper or metadata is required. The application supplies the language tag for each embedded file.
- Dots join path segments. `Player.Play` and `Player: { Play: "Play" }` address the same message. Keys are case-sensitive. Avoid ambiguous paths. Duplicate flattened keys invalidate the file.
- Use source text as a short key or give a stable key and a fallback message. Only translated calls are affected. Values from users or external services should be passed as arguments.
- Look up each key in the external file, then in the selected embedded file, then use the original message. Only the exact path is checked. For example, `Dialog.Download.Back` and `Dialog.Disconnect.Back` are independent. There is no lookup in parent or shared sections. A missing key falls back. An explicit `""` is an empty translation.
- In formatted messages, keep the same set of named placeholders as the original. Reordering and repetition are allowed. Write `{{` and `}}` for literal braces. Arguments are inserted once. An invalid template falls back for that message only.
- The Rust implementation selects the primary system locale or an explicit locale. It ignores case, treats underscores as hyphens and tries the full tag before parent tags. For non-Chinese languages it also accepts a single unambiguous regional variant. A missing match uses the original text.
- The external overlay is independent of the selected language. Save a complete replacement snapshot. Omitted keys stop overriding earlier values. Use `{}` to clear all overrides or delete the file.
- The watcher keeps the last valid snapshot during parse failures, an empty file or invalid structure. An invalid first file leaves the embedded translations available. A valid partial document can take effect during an edit.
- Keep the language object alive. Scopes see future updates. Returned strings are owned snapshots. Watch notifications run on a worker thread. Rebuild visible text on the UI thread after an update. A stopped watcher must be attached again.
