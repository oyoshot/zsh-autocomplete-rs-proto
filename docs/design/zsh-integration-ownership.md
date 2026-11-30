# Zsh integration ownership

How the Zsh adapter shares `self-insert` and the line hooks with other plugins.
Automatic Space and Enter expansion remain optional. Rust keeps expansion and
selection policy; the adapter keeps native context and widget invocation.

## Problem and decision

FSH treats registered builtin aliases as canonical builtin names. The previous
`_zacrs_saved_self_insert` alias made it invoke nonexistent
`._zacrs_saved_self_insert`, breaking every inserted character. The old reload
recovery also rewrote foreign saved aliases and dispatcher bodies, because it
reused delegate storage while references to that storage were still alive.

Use an exact ZLE capture under a dot-prefixed internal name and give the insertion
entry a stable function identity for the lifetime of its registered references.
A dot name follows the internal-widget convention used by the affected binders;
it is not an inaccessible namespace. The lifecycle, not the name alone, prevents
recursion and foreign-state repair on reload. No per-plugin callbacks are added.

A dedicated Space binding was rejected because native search readers inherit
bindings but reject user widgets. Pre-redraw alone was rejected because it is
not a one-event-per-key notification and can miss the final queued insertion.
The existing deferred-rendering boundary therefore remains, under the same
ownership rules as Space.

## Insertion ownership

`P` is public `self-insert`, `E` our entry function, `D` its exact private delegate,
and `F` another plugin's wrapper.

| Event | Operations |
| --- | --- |
| First attachment | Capture `P` as `D` using `zle -A`, then publish `E` at `P`. Builtin aliases, user widgets and completion widgets retain their actual ZLE identity. |
| Plugin before zacrs | `P=E -> D`, where `D` includes the earlier plugin. |
| Plugin after zacrs | `P=F -> saved E -> D`. Do not alter `F` or its saved entry. |
| Reload | Refresh our bodies/configuration, keeping active `E`, `D`, and the public entry. No new wrapper generation. |
| Disable / drained batch, public entry ours | Restore `D` at `P` only when Space is off and no other registered widget references `E`. This attachment can then be reused. |
| Registered reference to `E` survives | Keep `E` and `D`, even after disabling. Cache this decision to avoid repeated alias scans. |
| Re-enable with retained entry | Reactivate the same `E`; never recapture the outer wrapper as `D`. |
| Re-enable after unshared retirement | Capture again only if public metadata still matches our restored implementation. Builtin metadata is opaque; exact capture preserves its current implementation. |
| Independent public replacement | Leave it alone. An active retained entry may become unreachable. Reload does not reclaim it. |

Space-off bodies contain the existing batching delegate without Space checks.
A fresh disabled shell installs no Space wrapper. Typeahead can temporarily
attach the batching entry, and a plugin capturing that entry extends its lifetime
in the same way as an enabled Space entry. This is an explicit qualification of
zero disabled-feature overhead after live integration changes.

Captured registered user widgets retain their function identity across reloads;
our function body changes only within the same invocation contract. Supported
capture interfaces are `zle -A` and registered user widgets using `zle -N`.
Direct invocation or function-body copies of private `_zacrs_*` functions are
outside that contract. Their reachability cannot be established from ZLE state.
No foreign aliases are deleted, retargeted or renamed.

Ordinary insertion and expansion separators still delegate exactly once with
the existing ZLE flags and status. Cursor markers consume the trigger without
insertion. Native numeric counts, suffixes, search readers, recursive editors,
unknown syntax, popup invalidation and suggestion cleanup keep their existing
behavior. No IPC or Rust protocol changes are needed.

## Hooks and reload

Register fixed line-init and pre-redraw callbacks once. The line-init callback
conditionally resets the editing session alongside unconditional popup reset,
so toggling expansion never removes and readds dispatcher entries.

`add-zle-hook-widget` captures a nonstandard public entry before checking callback
duplicates. Re-registering after another plugin wraps that dispatcher can create
`dispatcher -> wrapper -> dispatcher`. On first attachment with such an existing
dispatcher alias, append only our callback to its standard `widgets` style,
preserving the existing entries, dispatcher function and public wrapper.
Otherwise use the standard helper. Reload performs neither registration path.

There are no observer callbacks, frozen dispatcher generations or fallback
publishers. A failed callback keeps the standard dispatcher's early return.
Removal of our callback or independent replacement of a public hook is respected,
including across reloads. Later registrations by other plugins still need to
respect the standard helper's limitation; zacrs does not patch their dispatcher.
Accept/cancel widgets and Tab are installed initially and preserved on reload.

Upgrade from the old mutable-delegate adapter requires a fresh shell: an early
source guard refuses the mixed lifecycle before changing helpers or widgets.

## Cost

A captured entry that has been disabled still forwards every inserted
character, which measured about 25 µs per character when this was introduced
(#166). The cost is deliberate: a fresh shell removes it without modifying
another plugin's state.

`shell/tests/insertion_ownership.zsh` repeats the checks against the real
plugins, with the arguments documented in [development.md](../development.md).

## References

- [Issue #166](https://github.com/oyoshot/zsh-autocomplete-rs-proto/issues/166)
- [ZLE widget contracts](https://zsh.sourceforge.io/Doc/Release/Zsh-Line-Editor.html)
- [FSH binding at the issue revision](https://github.com/zdharma-continuum/fast-syntax-highlighting/blob/4672ad5dd9ad68a7effc1476d65afb7c584ce2b3/fast-syntax-highlighting.plugin.zsh#L242)
- [Autosuggestions delegation](https://github.com/zsh-users/zsh-autosuggestions/blob/master/src/bind.zsh)
