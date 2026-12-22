# PdfCraft (fork)

A fork of [PdfCraft](https://github.com/storytold/pdfcraft), the Rust PDF engine, based on upstream release
**v0.18.2** (7faa4f35). The upstream README is kept as [README.upstream.md](README.upstream.md).

This fork is not affiliated with or endorsed by the ArtCraft Team.

## Changes from upstream

- `docs/brand/` (ArtCraft trademarks; forks must remove them) and `docs/images/` are removed, with their entries in
  `ATTRIBUTION.toml` / `ATTRIBUTION.md`; `NOTICE` says so. `crates/ui-egui/src/widgets.rs` shows text instead of
  the logos.
- New read-only tool `page_render_sync` (`crates/automation/src/render_sync.rs`, tests in
  `crates/automation/tests/render_sync.rs`): drives the document's background render pool from a polling client
  and writes finished pages / tiles as raw premultiplied BGRA files.
- `redact_mark` takes `fill: "none"`: no box is drawn when the mark is applied, and only the text under it is
  removed (`crates/annot`, `crates/redact`).
- `page_add_text` / `content_update` take `font_file` + `font_index`: added text drawn as vector glyphs of any
  TrueType/OpenType file, so any script it covers works (`crates/fonts/src/shaping.rs`, `crates/edit/src/added`).
- Paragraph grouping joins touching runs drawn through different subsets of one font
  (`crates/edit/src/text_regions/grouping.rs`).
- No width calibration from a run its font cannot re-encode (`crates/edit/src/text_regions/styled.rs`).
- `text_font_import` accepts any face whose own permission allows editable embedding
  (`crates/edit/src/text/editor.rs`).
- `doc_watermark` scale up to 10, and picture watermarks are clipped to the page (`crates/automation/src/documents.rs`,
  `crates/edit/src/apply.rs`).
- `pdfcraft-cli.exe` carries an app icon on Windows (`apps/pdfcraft-cli/build.rs`).
- Backported from later upstream releases: a crash fix in `vendor/hayro-syntax`, clips respected by the Office
  export, and ruled tables in the Word export.

Each change has its own test.

## Building

```bash
cargo build --release --locked -p pdfcraft-cli
```

## Licence

MIT OR Apache-2.0: see [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), [NOTICE](NOTICE) and
[ATTRIBUTION.md](ATTRIBUTION.md).
