# The grenade lineup library (ships with the app)

`<map>.lineups.lsp`: `throw` lines of the Tactics format (ids 5000+), read by the Practice page and
written into the game as `maps/<map>.lineups.lsp` before a practice game (the brain reads it there,
read-only). Era lineups are fit from the 2008-09 pro demos (tactics-research/demos) and kept only
when an exact rethrow on our map file lands within the lineup's radius; `n=` is how often pros threw
it, `lib=era|book|community`. Verification notes: ~/loner-strike-bench/practice-plan/era-lineups-verify.md.
