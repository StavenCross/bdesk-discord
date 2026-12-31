# Desktop integration

The Rust executable implements [Bdesk plugin API v1](https://github.com/StavenCross/bdesk/blob/main/docs/plugins.md). Build and enable it with the [installation guide](../README.md#install). Run `cargo test --locked` to check selection, input conversion and draft handling.

Every call uses the supplied BDESK_BIN and the caller’s explicitly selected checkout (Agent Desktop by default). It needs a focused English Discord Flatpak with Linux accessibility enabled. Quick Switcher results are selected by complete fields. The title is checked after selection. Human Desktop commands use a non-minimized Discord window identified by KDE class on the main display. Agent Desktop commands use a focused owned application. Foreground shortcuts require a live window. The Human Desktop uses the Bdesk pointer shortcut API, while the Agent Desktop batches chords in plans. Conversation reads walk semantic containers to the named list, then read rendered articles in display order. They cannot prove history completeness.

There is no private service connection, stored conversation index or delivery retry. A successful Enter action only reports keyboard dispatch. The caller chooses the destination and decides whether to send. Recheck the conversation if focus, the visible draft or the outcome is unclear.

The plugin reads the selected AT-SPI bus directly for Discord titles, article labels and plain text in nested editors. It requires a unique Discord frame and document. It rejects rich drafts and ambiguous editors. Bdesk supplies BDESK_DESKTOP and the session environment, checks checkout and dispatches all input. The manifest allows 90 seconds per command.
