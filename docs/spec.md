# Desktop integration

The Rust executable implements [Bdesk plugin API v1](https://github.com/StavenCross/bdesk/blob/main/docs/plugins.md). Build and enable it with the [installation guide](../README.md#install). Run `cargo test --locked` to check selection, input conversion and draft handling.

Every call uses the supplied BDESK_BIN and the caller’s Agent Desktop checkout. It needs a focused English Discord Flatpak with Linux accessibility enabled. Quick Switcher results are selected by complete fields. The title is checked after selection. Conversation reads walk semantic containers to the named list, then read rendered articles in display order. They cannot prove history completeness.

There is no private service connection, stored conversation index or delivery retry. A successful Enter action only reports keyboard dispatch. The caller chooses the destination and decides whether to send. Recheck the conversation if focus, the visible draft or the outcome is unclear.
