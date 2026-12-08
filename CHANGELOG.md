# Changelog

Unreleased development changes since 1.2.2 (2026-12-04), newest first. Generated from
`docs/changes/*.json`: edit the structured records, then run `python3 scripts/project_memory.py render`.
Each line links its record and the full text in the monthly history
([docs/changelog](docs/changelog/)); release notes are in [docs/releases](docs/releases/).

- 2026-12-08 — Report reference-mapped code entries as a separate, opt-in coverage layer ([record](docs/changes/2026-12-08-reference-seed-layer.json), [details](docs/changelog/2026-12.md))
- 2026-12-08 — Post missions on the pub board by RAM and observe the full-board path ([record](docs/changes/2026-12-08-mission-board-insertion.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Observe zombie_countdown on a knocked-out zombie ([record](docs/changes/2026-12-07-zombie-countdown.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Observe zombie and check removal counters on dismissal, defeat and prison ([record](docs/changes/2026-12-07-zombie-and-removals.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Explain the turn copies, the 0xE4 ability byte and +0x101 ([record](docs/changes/2026-12-07-turn-struct-and-ability-constants.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Identify the turn-order forecast, enemy ability templates and Marche's speed bonus ([record](docs/changes/2026-12-07-turn-forecast-and-templates.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Tie terrain flag bits to their EUR readers and to unit positions ([record](docs/changes/2026-12-07-terrain-flag-bits.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Observe Parley raising the removed unit's parley_removals ([record](docs/changes/2026-12-07-parley-counter.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Observe Oust and Wyrmtamer raising the removed unit's counters ([record](docs/changes/2026-12-07-oust-wyrmtamer-counters.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Confirm mission cancellation, clear and reward fields on the EUR pub screen ([record](docs/changes/2026-12-07-mission-pub-screen.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Resolve the mission required-item contradiction from EUR code and saved states ([record](docs/changes/2026-12-07-mission-item-scan-resolved.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Read the EUR mission dispatch rating and name four mission selectors ([record](docs/changes/2026-12-07-mission-dispatch-rating.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Observe mission-board refreshes across month rollovers on EUR ([record](docs/changes/2026-12-07-mission-board-rollover.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Read the EUR mission acceptance predicate and record its item-scan contradiction ([record](docs/changes/2026-12-07-mission-acceptance-predicate.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Name the map descriptor fields and verify the terrain run format on EUR ([record](docs/changes/2026-12-07-map-terrain-fields.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Map the enemy unit template layout and close DREF-10 ([record](docs/changes/2026-12-07-enemy-template-layout.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Trace 0xEE ability bytes to the All Jobs & All Abilities cheat ([record](docs/changes/2026-12-07-ee-ability-cheat.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Name the required dispatch job and check the AI Zombie test on EUR ([record](docs/changes/2026-12-07-dispatch-roster-and-zombie-test.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Read the dispatch base score and name the favored dispatch job ([record](docs/changes/2026-12-07-dispatch-base-score.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Refresh the public ROM coverage snapshot and import the EUR status-flag map ([record](docs/changes/2026-12-07-coverage-refresh-and-status-flags.json), [details](docs/changelog/2026-12.md))
- 2026-12-07 — Map the 92 internal effect cases to abilities and status bits on EUR ([record](docs/changes/2026-12-07-ai-effect-cases.json), [details](docs/changelog/2026-12.md))
- 2026-12-06 — Measure AP gain on the ability-state bytes ([record](docs/changes/2026-12-06-ap-gain.json), [details](docs/changelog/2026-12.md))
- 2026-12-05 — Check every unit stat through the original getter ([record](docs/changes/2026-12-05-unit-getter-all-stats.json), [details](docs/changelog/2026-12.md))
- 2026-12-05 — Check unit resistances, equipment and knockout counters ([record](docs/changes/2026-12-05-unit-gear-resistances-kos.json), [details](docs/changelog/2026-12.md))
- 2026-12-05 — Observe unit field names in ordinary play ([record](docs/changes/2026-12-05-unit-fields-in-play.json), [details](docs/changelog/2026-12.md))
- 2026-12-05 — Measure status durations in advanced battles ([record](docs/changes/2026-12-05-status-durations-in-play.json), [details](docs/changelog/2026-12.md))
- 2026-12-05 — Map which jobs inflict each status and measure them in play ([record](docs/changes/2026-12-05-status-classes.json), [details](docs/changelog/2026-12.md))
- 2026-12-05 — Show live battle units and the RNG state in a debug panel ([record](docs/changes/2026-12-05-live-unit-panel.json), [details](docs/changelog/2026-12.md))
- 2026-12-05 — Map blind, poison and toad to live status flag bits ([record](docs/changes/2026-12-05-live-status-flags.json), [details](docs/changelog/2026-12.md))
- 2026-12-05 — Keep desktop builds running when the log directory is unavailable ([record](docs/changes/2026-12-05-fallback-desktop-build-logs.json), [details](docs/changelog/2026-12.md))
- 2026-12-05 — Read the announcement case rules ([record](docs/changes/2026-12-05-announcement-case-rules.json), [details](docs/changelog/2026-12.md))
- 2026-12-05 — Decode the unit ability state and observe stop, protect, immobilize and disable ([record](docs/changes/2026-12-05-ability-state-and-stop.json), [details](docs/changelog/2026-12.md))
