# toast_application

The use cases of the toasts. A program sends an `Announcement` or a `Dismissal` to the `Announcer`,
and a `ToastQuery` yields the toasts to show. The crate declares the driven port `QueueStore` and
publishes only types of its own: no other crate names the core.

It belongs to the layer `application` and has the tags `toast` and `application`. It is compiled for
the browser as well as for Linux. Its tests are pure and run with
`cargo nextest run --profile debug -p toast_application`.

## The book

- [The announcer](docs/announcer/README.md)
- [The announcement](docs/announcement/README.md)
- [The status](docs/announcement/status/README.md)
- [The lifetime](docs/announcement/lifetime/README.md)
- [The dismissal](docs/dismissal/README.md)
- [The store of the queue](docs/queue_store/README.md)
- [The record of the queue](docs/queue_store/record/README.md)
- [The toast](docs/toast/README.md)
- [The identifier](docs/toast/identifier/README.md)
- [The list of the toasts](docs/toast/list/README.md)
- [The query](docs/toast/query/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
