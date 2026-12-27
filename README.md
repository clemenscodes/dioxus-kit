# dioxus-kit

App-agnostic utilities for Dioxus web apps.

## Usage

Add it as a git dependency, pinned to a tag:

```toml
[dependencies]
dioxus-kit = { git = "https://github.com/clemenscodes/dioxus-kit", tag = "v0.5.1" }
```

## The building blocks of domain driven design

`crates/stack/domain_driven_design` holds a copy of the crates
`stack_domain_driven_design_core` and
`stack_domain_driven_design_adapter_repository_memory`, the same content as
every other repository that inlines them. The frames of this kit build on the
`Render` and `Frame` of browser-kit, whose regions ask for the `Model` of that
crate.

The rule: there is exactly one copy of these crates in an application. The kit
keeps its own copy for its own build and tests, and replaces the copy of
browser-kit with it:

```toml
[patch."https://github.com/clemenscodes/browser-kit"]
stack_domain_driven_design_core = { path = "crates/stack/domain_driven_design/core" }
```

Every application that uses the kit replaces the copies of both kits with its
own inlined copy:

```toml
[patch."https://github.com/clemenscodes/browser-kit"]
stack_domain_driven_design_core = { path = "crates/stack/domain_driven_design/core" }
stack_domain_driven_design_adapter_repository_memory = { path = "crates/stack/domain_driven_design/adapter/repository/memory" }

[patch."https://github.com/clemenscodes/dioxus-kit"]
stack_domain_driven_design_core = { path = "crates/stack/domain_driven_design/core" }
stack_domain_driven_design_adapter_repository_memory = { path = "crates/stack/domain_driven_design/adapter/repository/memory" }
```

The order of a release: commit and tag browser-kit first, then move this kit
to that tag and tag it, then move every application to both tags and add the
patches of both kits.
