# WordCraft (fork)

[storytold/wordcraft](https://github.com/storytold/wordcraft) at the release named in `UPSTREAM`, with a few
changes. Upstream's own README is `README.upstream.md`.

This fork is not affiliated with or endorsed by the ArtCraft Team.

## Changes from upstream

- `docs/brand/` (ArtCraft trademarks) and `docs/images/` are removed, with their `ATTRIBUTION.md` rows; `NOTICE`
  says so.
- `apps/wordcraft-cli/build.rs` + `assets/app-icon/wordcraft-cli.res` give `wordcraft-cli.exe` WordCraft's icon
  on Windows.
- A turned text box inside a group now turns its text with the box (`crates/layout/src/floats.rs`, test
  `a_turned_text_box_in_a_group_turns_its_text`).

## Building

```bash
cargo build --release --locked -p wordcraft-cli
```

Licence: MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).
