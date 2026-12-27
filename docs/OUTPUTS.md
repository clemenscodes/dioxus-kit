# The outputs

Every output of the flake is a row of this table, and the gate `outputs` refuses a flake and a table
that do not state the same thing. A row whose name contains `<crate>` is a row for every crate under
`crates`.

| Output | Kind | What it is |
|---|---|---|
| `<crate>` | check | the crate, built and tested |
| `coverage-<crate>` | check | the regions of the crate its tests reach |
| `licenses` | check | the license of every crate against the list of `deny.toml` |
| `compilation-browser-<crate>` | check | the crate, compiled for the browser |
| `gates` | check | every gate that judges the tree |
| `gates` | package | the program that judges the tree, the coverage and the message of a commit |
| `default` | shell | the dev shell `dioxus_kit` |
| `formatter` | formatter | the formatter of `nix fmt` |
