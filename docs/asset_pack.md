# Asset files and the compiled pack

Editable game assets for the EUR ROM, and the single file the game loads them from. Text is
the first supported family. Plan and open work:
[asset pipeline checklist](development/ASSET_PIPELINE_TODO.md).

```text
verified dataset  ->  asset files (JSON)  ->  pack  ->  game
   read-only           people edit these      recomp assets build      --assets PACK
```

## Compatibility rules

User decision, December 12, 2026. They bind from the first public release that accepts mods;
until then the formats can still change.

1. **Mods ship as asset files, never as packs.** A pack fits one game version, so the game
   builds it from the files. `--assets` accepts the folder directly for this reason.
2. **A published format version never changes.** An incompatible change gets a new schema
   name, such as `ffta-text-2`, and the same release ships a converter from the previous
   one. Old files then keep loading without work from their authors. Adding an optional
   field does not need a new version.
3. **Names are permanent.** Locale codes, table names and entry numbers do not change after
   publication. A better title is added beside the name.
4. **One frozen sample mod per version** stays in `crates/recomp/fixtures/assets/` and must
   keep loading. The samples contain original text only.

| What changes | Effect on a mod |
|---|---|
| Dataset or extractor | None |
| Pack layout | None: the game builds a new pack |
| A native system replaces original code | None intended: limits may grow, not shrink |
| Asset file format, compatible addition | None |
| Asset file format, new version | Converted on load |
| A change of meaning that cannot be converted | The author must update it; avoid these |

## Change a line of text

```sh
recomp assets export-text <dataset> my-assets     # writes 5 MB of JSON, all languages
# copy the files to change into another folder, keep only the entries you edit
recomp assets build <dataset> my-edits my.ffpack
recomp play <rom> --assets my.ffpack        # or --assets my-edits
```

`<dataset>` is an extracted `e392` dataset folder, the one with `manifest.toml`. The exported
files are game data: keep them out of commits and packages.

`my-edits/text/it/strings/menu_labels.json`:

```json
{
  "schema": "ffta-text-1",
  "locale": "it",
  "table": "strings/menu_labels",
  "entries": { "0008": "Cammina" }
}
```

- A folder may hold only the changed files, and a file only the changed entries. Entries
  equal to the original are ignored.
- The path must match `text/<locale>/<table>.json`. Unknown files, keys, locales and tables
  are errors, so a typing mistake is never skipped in silence.
- The build reports every problem at once and then stops. The previous pack stays in place.
- Export refuses an existing folder, so it cannot overwrite edits.
- `--assets` takes a pack or the edit folder itself. A folder is compiled at each start and
  implies `--rom-data`. `play`, `runc` and `frames` accept it.
- `recomp assets inspect <pack>` lists what a pack changes.

## Text tables

Locales are `en`, `fr`, `de`, `it`, `es`. Entry numbers are the same in all five.

| Tables | Entries per locale | Content |
|---|---:|---|
| `strings/` 9 tables | 3,220 | menu labels, names, missions, places |
| `archives/archive_00`–`28` | 3,407 | help, descriptions, shop and mission text |
| `dialogue/bank_00`–`76` | 8,202 | event dialogue |

## Markup

Ordinary characters are the letters, digits, accents and punctuation of the game font
([glyph map](rom_data_text.md#readable-glyph-names)). A space is the game's command `73` and
a line break is command `6e`.

| Token | Meaning |
|---|---|
| `{63}`, `{3e:10}` | Game command, then its operand bytes, all in hexadecimal |
| `{g0fb}` | Font glyph without a known character, by hexadecimal ID |

Keep the commands of the original entry, above all those at the end such as `{61}{63}`.
Their names are not settled yet. In dialogue `{70}{63}` separates two pages and `{61}{63}`
ends a message. The builder checks that a command exists and has the right number of
operands. It does not check that a sequence makes sense.

## Limits

- **Length:** an entry may not expand to more bytes than the longest original entry of its
  table in any language. Dialogue banks share one limit. The game copies text into RAM
  buffers whose sizes are not documented, so this is the size known to fit.
- **Width:** the game does not wrap lines. Text past the box edge is cut or drawn outside
  it: "Azioni varie" loses its end in the battle menu. The builder does not check this.
- **Lines:** a box shows as many lines as the original design, two in the help box.
- **Characters:** only glyphs in the game font.
- **Table size:** an archive or dialogue bank may not exceed 64 KiB, because the game
  indexes it with 16-bit offsets.

## How an edit reaches the game

Original code still reads GBA-format bytes from ROM addresses. The pack holds the replacement
bytes for a few of those addresses, plus new data from guest offset 16 MiB, past the end of
the cartridge. Longer text therefore never overwrites its neighbours.

| Family | What moves past 16 MiB | What points to it |
|---|---|---|
| Strings | the edited string | its 32-bit table entry |
| Archives | the whole archive, rebuilt | the root literal of the original selector routine |
| Dialogue | the whole bank, rebuilt | every top and variant offset that selects the bank |

Edited programs are stored uncompressed and keep their other header bits. Unchanged programs
in a rebuilt archive keep their exact source bytes.

The bus checks the pack before the decoded dataset and the cartridge image. The interpreter
and translated code use the same reads. `--assets` works with or without `--rom-data`.

## Saves

Cartridge saves (`.sav`) do not depend on the pack.

Snapshots do: guest RAM can hold pointers to relocated text. The ROM identity inside a
snapshot therefore also covers the active pack's content.

| Snapshot made | Loads |
|---|---|
| without modified assets | in any session; the file is the same as before packs existed |
| with modified assets | only where the pack serves the same bytes; otherwise it is refused with a message |

Changing any edit makes earlier modified snapshots unusable, so use the in-game save while
editing. Snapshots share the normal slots.

## Pack file, version 1

Little-endian. Implementation: `crates/gba-core/src/asset_pack.rs`.

| Offset | Size | Field |
|---:|---:|---|
| 0 | 8 | `FFTAPACK` |
| 8 | 4 | version, 1 |
| 12 | 32 | SHA-256 of the base ROM |
| 44 | 32 | SHA-256 of the dataset manifest |
| 76 | 4 | segment count |
| 80 | 4 | payload length |
| 84 | 12 each | segments: guest ROM offset, length, payload offset |
| — | — | payload |
| end | 32 | SHA-256 of everything before it; also the pack ID |

Segments are sorted, non-empty and do not overlap. They end at or before guest offset 32 MiB.
The same edits always give the same file. A pack with a bad checksum, another version or a
different ROM is refused.

## Evidence

- All 74,145 EUR text entries convert to markup and back without loss. Building an unedited
  export gives an empty pack.
- An edited last entry in all 115 tables and five languages resolves through the original
  pointers, and the sampled neighbours keep their content.
- In `recomp runc`, Italian: a longer menu label, dialogue line and help message appear in
  place of the originals. Without the pack the dialogue scene gives the original frame hash.

Both tests that cover every entry need the private ROM: set `FFTA_STATE_TEST_ROM` and run
`cargo test -p gba-core text_assets -- --include-ignored`.

## Not covered yet

- In `recomp play` the pack is attached and checked at startup, but no edited text was
  viewed in the window. There is no menu entry yet.
- No Windows or Wine run of this feature.
- Text in `text.localized-inline-ui` and text drawn as graphics is not exported.
