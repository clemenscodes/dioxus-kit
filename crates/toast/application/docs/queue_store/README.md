# The store of the queue

`QueueStore` is the driven port that owns the queue, and a `QueueRecord` crosses it. `read_record`
yields the record and `save_record` replaces it. `observe_record` yields the record too, and whatever
shows it is shown again after the next `save_record`. The commands read and the query observes, so a
command never subscribes its caller.
