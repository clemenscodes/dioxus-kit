# The store of the queue

`QueueStore` is the driven port that owns the queue. `read_queue` yields the queue and `save_queue`
replaces it. `observe_queue` yields the queue too, and whatever shows it is shown again after the next
`save_queue`. The commands read and the query observes, so a command never subscribes its caller.
