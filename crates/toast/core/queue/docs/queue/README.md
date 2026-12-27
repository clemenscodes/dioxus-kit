# The queue

`Queue` contains ten toasts at most. `append_announcement` adds the toast of an announcement at the
end and removes the oldest toast where the queue is full. `remove_toast` removes the toast of an
identifier, and a queue without that toast stays as it is, since the limit may have removed the toast
before a person dismisses it. A reference to the queue iterates over its toasts.
