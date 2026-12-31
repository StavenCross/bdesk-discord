# Contributing to Discord for Bdesk

We welcome bug reports, clearer examples and fixes for the Linux desktop plugin. For a new command or a change to how the plugin selects a conversation or sends a message, open an issue first. Describe the task and what you expect to happen. Small fixes can go straight to a pull request.

## Reproduce the problem safely

Include the Bdesk and plugin versions, the desktop you used and the behavior you observed. Use fictional conversations and synthetic accessibility data. Leave out real messages, account details, tokens, clipboard contents and private screenshots.

Use an offline simulation for desktop examples. You can run the Rust tests without signing in to Discord. Read the [account restrictions](README.md#discord-for-bdesk) before trying desktop input.

## Submit a change

Fork the repository and create a topic branch from main. Use a Rust toolchain that supports edition 2024. For a behavior change, add a regression test in [the test suite](src/tests.rs) and confirm it catches the problem before making the fix.

Run these commands from the repository root.

```bash
cargo fmt --check
cargo test --locked
```

Update any affected examples. Open a pull request against main and describe what changed, how you tested it and what remains untested. For documentation changes, check that the links and examples still match the plugin.
