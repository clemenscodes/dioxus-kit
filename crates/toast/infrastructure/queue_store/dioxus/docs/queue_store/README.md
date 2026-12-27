# The store in a signal

`QueueStore::from(())` creates the signal in the current scope, so it is called in a hook, and the
signal lives as long as that component. The store is `Copy`, and so is an `Announcer` made from it.

A component provides the announcer as a context and shows the toasts with visuals of its own:

```rust
let announcer = use_context_provider(|| Announcer::from(QueueStore::from(())));
let toasts = announcer.resolve_query(ToastQuery);
```

A descendant announces a toast:

```rust
let announcer: Announcer<QueueStore> = use_context();
let announcement = Announcement::from((Status::Success, title));
announcer.dispatch_command(announcement);
```

Outside a hook, `consume_context` yields the same announcer.
