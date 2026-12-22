# DeckCraft (fork)

[storytold/deckcraft](https://github.com/storytold/deckcraft) at the release named in `UPSTREAM`. Upstream's own
README is `README.upstream.md`.

This fork is not affiliated with or endorsed by the ArtCraft Team.

## Changes from upstream

- `docs/brand/` (ArtCraft trademarks) and `docs/images/` are removed, with their `ATTRIBUTION.md` rows; `NOTICE`
  says so.
- `apps/deckcraft-cli/build.rs` + `assets/app-icon/deckcraft-cli.res` give `deckcraft-cli.exe` DeckCraft's icon
  on Windows.

## Building

```bash
cargo build --release --locked -p deckcraft-cli
```

Licence: MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).
