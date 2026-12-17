# LocaleYAML

LocaleYAML is a Rust library for translating apps with YAML. It uses [SharedYAML](https://github.com/kannagi0303/SharedYAML) to watch an optional file while the app runs.

## Install

Add this to your Cargo.toml.

```toml
[dependencies]
localeyaml = { git = "https://github.com/kannagi0303/LocaleYAML.git" }
```

## Rust

```rust
use localeyaml::{Event, I18n};

let mut ui = I18n::system(&[
    ("ja-JP", include_str!("ja-JP.yaml")),
    ("zh-TW", include_str!("zh-TW.yaml")),
])?;

ui.watch("MyApp.lang", |event| {
    if event == Event::Updated {
        // Send a redraw request to the UI thread.
    }
})?;

let player = ui.scope("Player.Playback");
let play = player.text("Play");
let question = ui.scope("Dialog.Delete").format("Confirm", "Delete “{title}”?", &[("title", "Demo")]);
```

English is the original text in this example. It needs no English YAML file.

Use `I18n::new("ja-JP", &languages)` to select a language explicitly. Use `I18n::default()` for source text only. The app chooses the override path. Use an absolute path to make it independent of the working directory.

## Translation files

Both embedded and external files use the [same format](spec/format.md). For example, `ja-JP.yaml` can contain the following entries.

```yaml
Player:
  Playback:
    Play: 再生
Dialog:
  Delete:
    Confirm: "「{title}」を削除しますか？"
```

A user can change one button by saving just these lines in `MyApp.lang`.

```yaml
Player:
  Playback:
    Play: Start
```

The change applies after saving. Remove the entry to restore the built-in translation. The library never writes to this file.

## License

[MIT](LICENSE)
