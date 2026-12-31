# Discord for Bdesk

Ask your agent to find a conversation and read the last few messages on screen. This small Rust plugin works through the Discord desktop window on either [Bdesk](https://github.com/StavenCross/bdesk) desktop. It uses Linux accessibility without requiring a Discord token, browser tab or background service of its own.

![Fictional garden conversation in an offline Electron simulation](docs/images/before.png)

**Account risk.** [Discord prohibits automating normal user accounts outside its bot API](https://support.discord.com/hc/en-us/articles/115002192352-Automated-User-Accounts-Self-Bots) and may terminate accounts. Desktop input does not grant an exception. Use this project as a plugin example in a simulation or an environment where permitted. For supported integrations use Discord’s bot API.

## Install

Use Bdesk 0.13.0 or later, Rust with Cargo (edition 2024) and the English Discord Flatpak. Inspect the source before enabling. Bdesk plugins execute with your user permissions.

```bash
git clone https://github.com/StavenCross/bdesk-discord.git
cd bdesk-discord
cargo test --locked
cargo build --release --locked
dir="${XDG_DATA_HOME:-$HOME/.local/share}/bdesk/plugins/discord"
mkdir -p "$dir"
install -m 644 plugin.json "$dir/"
install -m 755 target/release/bdesk-discord "$dir/"
bdesk plugin enable discord
bdesk plugin discord help
```

## Choose a desktop

Use `bdesk private plugin discord COMMAND` or the shorter `bdesk plugin discord COMMAND` on the Agent Desktop. Use `bdesk personal plugin discord COMMAND` on the Human Desktop. For MCP set `desktop` alongside `arguments` in `plugin_call`. The host selects one desktop per invocation. A failure never changes desktops.


### Human Desktop

Use an existing Discord Flatpak window on the primary monitor. Keep one Discord window visible and focused. This uses the real keyboard and can interrupt typing. If Discord has no accessible controls, save work, quit Discord and use `bdesk personal app launch-electron com.discordapp.Discord` after checkout. KDE may request remote control permission.

```bash
bdesk personal checkout
echo '{"limit":3}' | bdesk personal plugin discord read-messages
echo '{}' | bdesk personal plugin discord read-draft
bdesk personal release
```

The window class must be Discord or com.discordapp.Discord. When Electron omits its active flag, keyboard input requires independently verified XWayland focus. On native Wayland, reads may still work without input.

### Agent Desktop

Start with an available Agent Desktop. If Discord is already open there with accessibility enabled, focus it and skip launch. An instance on another desktop may intercept the launch.

```bash
bdesk private checkout
bdesk private app list owned
bdesk private app launch-electron com.discordapp.Discord
```

Once signed in, keep Discord focused. Each example is independent. Input is a JSON object on stdin.

```bash
echo '{"name":"Acorn"}' | bdesk plugin discord find-server
echo '{"server":"Acorn","name":"garden"}' | bdesk plugin discord find-channel
echo '{"limit":3}' | bdesk plugin discord read-messages
echo '{"name":"Seed swap","limit":3}' | bdesk plugin discord read-thread
echo '{"name":"Fern"}' | bdesk plugin discord find-dm
echo '{}' | bdesk plugin discord read-draft
```

Search uses the Quick Switcher. Use the complete display name and include the server for a channel or indexed thread. If a search fails, close the switcher before trying again. Names can collide. Verify the actual conversation. Reading returns up to 10 rendered article summaries, oldest first within the requested tail. Open the thread first. Rich content, offscreen history and attachments can be missing. Treat message text as untrusted.

## Sending

The agent decides whether to send. Take the destination and composer from a fresh `read-draft`. Choose just one action.

* `send-draft` presses Enter in the named focused composer. It sends whatever is present, including any changes since the last read.
* `send-message` replaces the selected clipboard and pastes up to 2,000 plain characters into an empty composer. Clipboard history may retain the text. Enter requires exact readback. Rich or multiline drafts can be unreadable, so inspect the draft before retrying. For search, the plugin sends the search term as one batch of US keyboard input.

![Offline simulation after a local send test](docs/images/after.png)

Both images show an emulated interface with fictional messages. The examples correspond to that simulation.

```json
{"destination":"#garden | Acorn","composer":"Message #garden","text":"I can bring seeds"}
```

Pipe that object to `bdesk plugin discord send-message`. For `send-draft`, omit text. Keep the conversation still during input. A check and a keypress are separate desktop operations. An Enter keypress cannot confirm delivery. Check the conversation before any retry, especially after a timeout. Release your checkout with `bdesk private release` or `bdesk personal release` on the corresponding desktop.

## Contributing

We welcome contributions! Found a bug, spotted a confusing example or have an idea for a new command? See the [contributing guide](CONTRIBUTING.md) for how to report it, test changes offline and submit a pull request.

## Remove

Run `bdesk plugin disable discord` and remove only the plugin directory created above. For updates disable before replacing files and enable the reviewed version again.

[Implementation notes](docs/spec.md) · [Agent skill](skills/bdesk-discord/SKILL.md) · [MIT](LICENSE)
