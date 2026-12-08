# knowledge-base/ - rust-lowering-chains-lensed's tad base

The editor core's decisions, research, backlog and the author's turns, as tad (creation-guidelines/tad-engine) keeps
them. The root tad.toml names this folder, so tad and ikb find it from anywhere in the repository; the pin
(idealkb.toml) stays at the root. Ask it, never read data/: [AGENTS.md](AGENTS.md).

## Map

- `tables.toml` - the tables and the rules across them; the part between the idealkb marker lines is ideal-knowledge-base's
- `data/` - the base: one JSON object per line per table, the source of every record
- `records/` - the named records `ikb` writes through, one SQL file each (`subject.sql` is this base's own)
- `queries/` - the named queries `tad q` answers, one SQL file each
- `docs/` - the pages rendered from `data/` by `tad render`; never edited by hand
- `bin/` - idealkb's generic tools for a base (`install-tad.sh`, `install-ikb.sh`, `check-licences.sh`)
