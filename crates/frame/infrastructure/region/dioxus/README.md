# frame_infrastructure_region_dioxus

`EmptyRegion` fills the port `Region` of `browser_application` with an element of Dioxus that shows
nothing. A frame without a header or a footer names it as the type of that region.

It belongs to the layer `infrastructure` and has the tags `frame` and `infrastructure`. It is compiled for
the browser as well as for Linux. Its tests are pure and run with
`cargo nextest run --profile debug -p frame_infrastructure_region_dioxus`.

## The book

- [The empty region](docs/empty_region/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
