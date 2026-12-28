# toast_core_announcement

What a program announces to a person: a status, a title, an optional description and the lifetime of
the toast that shows it. Every part is a value object of its own.

It builds without the standard library, and only `toast_application` names it.

It belongs to the layer `domain` and has the tags `toast` and `domain`. It is compiled for
the browser as well as for Linux. Its tests are pure and run with
`cargo nextest run --profile debug -p toast_core_announcement`.

## The book

- [The announcement](docs/announcement/README.md)
- [The title](docs/title/README.md)
- [The description](docs/description/README.md)
- [The status](docs/status/README.md)
- [The lifetime](docs/lifetime/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
