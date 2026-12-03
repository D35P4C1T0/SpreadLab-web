# Champions Raw Data

This folder stores source-format data used by the Pokemon Champions calculator
port before normalization into Rust models.

- `items.json`: Champions item names.
- `regulation_m_a_pokemon.json`: current Regulation M-A legal Pokemon roster.
- `regulation_m_b_additions.json`: Regulation M-B Pokemon added on top of the
  Regulation M-A roster.
- `regulation_m_c_additions.json`: Regulation M-C additions over M-B (26 regular
  roster entries for 23 species, plus six Megas). Squawkabilly includes all four
  plumage forms in the normalized data.
- `regulation_m_d_additions.json`: Regulation M-D additions over M-C (26 regular
  roster entries for 24 species including Battle Bond Greninja and all three
  Tatsugiri forms, plus four Megas: Mega Latias, Mega Latios, Mega Heatran, and
  Mega Tatsugiri).
- `champout/raw/*.json`: vendored Project Pokemon `champout` dumps used as a
  richer source for Pokemon/forms, moves, learnsets, and English text.
- `champout/meta/source.json`: source URLs and SHA-256 hashes for the vendored
  raw files.
- `generated/champions-data.json`: normalized data generated from the vendored
  `champout` dumps by `tools/normalize_champout.py`.
- `generated/reference-inventory.json`: exact active normal-dex inventory and
  bundled sets extracted from the pinned NCP JavaScript reference.

Reference source hashes, scope classification, oracle usage, and inventory
regeneration are documented under `tools/reference/`.

Refresh the vendored data with:

```bash
tools/fetch_champout.py
tools/normalize_champout.py
tools/generate_champions_rust.py
```

Regulation M-D was checked against [Serebii's Regulation M-D page](https://www.serebii.net/pokemonchampions/rankedbattle/regulationm-d.shtml)
on 2026-12-03. Stats, types, abilities, weights, and learnsets were refreshed from
[Project Pokemon champout](https://github.com/projectpokemon/champout); file hashes
are recorded in `champout/meta/source.json`.

`CHAMPIONS_CURRENT_SPECIES` / `champions_current_species` expose typed source-dump
metadata for constructing calculator inputs. `CHAMPIONS_ITEM_VALUES` exposes all
current typed items. The `CHAMPIONS_REFERENCE_*` APIs are tied to the pinned
M-D browser oracle at `3c31b622c229ff1db7dabe328bf51ef955f9ddcd`.
The reference inventory has 379 forms, 520 moves, 178 items, 229 abilities, and
352 sets.

Aura Guard is implemented as a contact damage reducer. Air Balloon, Normal Gem,
and terrain Seeds use the existing damage mechanics. Leek's critical-hit chance,
Rocky Helmet retaliation, switching items, trapping duration, and terrain duration
are outside the single-attack damage calculation; use explicit critical-hit and
battle-state inputs where applicable. Items still have typed identities and Fling
power for damage calculations.
