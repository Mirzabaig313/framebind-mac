# Framebind (the UI framework)

@AGENTS.md

`AGENTS.md` (imported above) is the map, the commands and the rules for `framebind/`. The first-party app's own code is in `../mobile/`, with its own `AGENTS.md`. The repository-wide rules in the root `CLAUDE.md` apply here too; where the two overlap, follow the stricter one, with two exceptions the maintainer set: file length and the place of tests in `framebind/` follow rule 18 of `AGENTS.md` (3,500 lines a file, a source file aiming at 1,500, a test module in its own file), not the root file's 500 and 1,000 (2026-11-18); and function length follows rule 19 (at most 100 lines for a new or changed non-test function; an existing longer function is not split for its length alone), not the root file's 60 (2026-11-22).
