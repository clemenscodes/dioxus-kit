# toast_core_queue

The toasts a person sees, in the order of their announcements. The queue is a value: every change
returns the next queue, and it reads no clock and no global counter.

It builds without the standard library, and only `toast_application` names it.

It belongs to the layer `domain` and has the tags `toast` and `domain`. It is compiled for
the browser as well as for Linux. Its tests are pure and run with
`cargo nextest run --profile debug -p toast_core_queue`.

## The book

- [The queue](docs/queue/README.md)
- [The toast](docs/toast/README.md)
- [The identifier](docs/toast/identifier/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
