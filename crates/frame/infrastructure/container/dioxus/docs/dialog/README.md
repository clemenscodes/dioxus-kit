# The dialog

`Dialog` shows the regions in the element with `role="dialog"`. That element receives the attributes
itself, so the `class` of the program styles and positions the dialog, and no element between them
collapses under a fixed position.

The dialog has no state. `open_state` states whether it is open, and `open_state_change` receives the
next state after the escape key or a click outside. `DialogRoot` of `dioxus-primitives` brings the
focus trap and both ways to close the dialog. The dialog does not lock the scrolling of the page.
