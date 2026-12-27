# toast_infrastructure_queue_store_dioxus

The store of the queue in a signal of Dioxus. `QueueStore` fills the driven port
`queue_store::QueueStore` of `toast_application`, so every component that resolves the query renders
again after a change of the queue.

It belongs to the layer `infrastructure` and has the tags `toast` and `infrastructure`. It is compiled for
the browser as well as for Linux. Its tests are pure and run with
`cargo nextest run --profile debug -p toast_infrastructure_queue_store_dioxus`.

## The book

- [The store in a signal](docs/queue_store/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
