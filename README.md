# lilyfetch

`lilyfetch` is a tiny Rust TUI for a personal day dashboard. It delegates to open-source programs instead of reimplementing their databases or APIs.

The executable is named `lfat` (short for Lily Fetch All Things). It shows today's calendar, tasks, BTC, social status, and system status. Press `q` or `Esc` to quit; press `r` to refresh.

It is an adapter around four existing open-source tools: `khal` for calendars, `taskwarrior` for tasks, `btop` for system status, and `curl` for the BTC endpoint. Social status can be supplied through `LFAT_X_STATUS`, `LFAT_INSTAGRAM_STATUS`, and `LFAT_YOUTUBE_STATUS`.

## Run

```sh
cargo run --release
```

To install the command locally:

```sh
cargo install --path .
```

