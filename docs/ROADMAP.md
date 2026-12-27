# Roadmap

This document states the finished product and nothing else: no history, no progress and no dates.

## Goal

Dioxus Kit is a set of libraries for web applications in Dioxus. It contains what every such
application needs and no application should write again, and it knows none of them. When it is finished,
a program composes its toasts and its frames from these crates and adds only its own look.

## Requirements

- Every crate compiles for `wasm32-unknown-unknown` and for `x86_64-unknown-linux-gnu`, so a program
  renders in the browser and on a server.
- No crate brings a style. A program passes its own `class` and every other global attribute.
- A toast has a status, a title, an optional description and a lifetime. A queue is bounded, and a full
  queue removes its oldest toast.
- A dialog traps the focus while it is open, and the escape key and a click outside request its closure.
- A frame has a body and may have a header and a footer.
- Every dependency has a license `deny.toml` lists.

## Approach

| Family | What it contains |
|---|---|
| `toast` | the domain of the toasts, their use cases and the store of the queue in a signal of Dioxus |
| `frame` | the containers of a frame and the empty region, as adapters for Dioxus of the traits of browser-kit |

The crates are used through git, pinned to a tag. A program is no part of this repository.
