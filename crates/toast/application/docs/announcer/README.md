# The announcer

`Announcer` is the application service. It is made from an adapter of the port `QueueStore` and is as
cheap to copy as that adapter. `dispatch_command` receives an announcement or a dismissal, and
`resolve_query` receives the query and yields the list of the toasts.
