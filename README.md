# Dioxus Kit

Building blocks for web applications in Dioxus that know no application: a queue of toasts, and the
containers of a frame, a card, a page and a dialog. They bring structure and behavior and no look, so
every program styles them itself.

## What it contains

| Crate | What it is |
|---|---|
| `toast_application` | the use cases of the toasts: `Announcer`, `Announcement`, `Dismissal` and `ToastQuery` |
| `toast_infrastructure_queue_store_dioxus` | the store of the toasts in a signal of Dioxus |
| `toast_core_announcement`, `toast_core_queue` | the domain of the toasts, which only `toast_application` reaches |
| `frame_infrastructure_container_dioxus` | `Card`, `Page` and `Dialog`, which show the regions of a `Frame` |
| `frame_infrastructure_region_dioxus` | `EmptyRegion`, the region of a frame that shows nothing |

The traits `Frame` and `Region` come from the crate `browser_application` of
[browser-kit](https://github.com/clemenscodes/browser-kit).

## Usage

A program depends on the crates it uses, each pinned to a tag:

```toml
[dependencies]
toast_application = { git = "https://github.com/clemenscodes/dioxus-kit", tag = "v0.7.1" }
toast_infrastructure_queue_store_dioxus = { git = "https://github.com/clemenscodes/dioxus-kit", tag = "v0.7.1" }
```

The `README.md` of each crate and its book under `docs` state how it is used.

## Development

`nix develop` enters the dev shell, and `moon ci --downstream deep --include-relations` is the gate.
`CLAUDE.md` and the files directly in `docs` contain the rules.

The license is MIT, and `deny.toml` lists the licenses a dependency may have.
