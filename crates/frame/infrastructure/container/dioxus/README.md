# frame_infrastructure_container_dioxus

The containers that show the regions of a `Frame` of `browser_application` in Dioxus: `Card`, `Page`
and `Dialog`. They bring structure and behavior and no look. A program passes its own `class` and every
other global attribute. Each takes its view, such as `CardView`, from the program.

It belongs to the layer `infrastructure` and has the tags `frame` and `infrastructure`. It is compiled for
the browser as well as for Linux. Its tests are pure and run with
`cargo nextest run --profile debug -p frame_infrastructure_container_dioxus`.

## The book

- [The card](docs/card/README.md)
- [The page](docs/page/README.md)
- [The dialog](docs/dialog/README.md)
- [The regions](docs/regions/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
