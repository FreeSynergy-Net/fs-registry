# Open work – fs-registry

These are the open items for this repo, moved here from the central checklist on 10.12.2026.

- [ ] 08.12. program-code gate: fs-registry is over its limit (source 141 files / 11321 lines, limit at the measured state 140/11267) - reduce the source, do not raise the limit
- [ ] 21.12. Activity fields break a hub test · Activity fields break the test fs-hub fs-registry-client push_plan/tests.rs:20 when pinned (loud, intended)
- [ ] 21.12. Allowed sources: one name for all interface crates · All lines of the interfaces repo must be listed under one name in the allowed sources (pull request, review, user merges)
- [ ] 21.12. Crates index entries for person service 0.1.0 · fs-person and fs-person-service 0.1.0 must be in the index (crates PR 13), blocking the event module CI
- [ ] 21.12. Crates index repo has no CI run · fs-crates has no CI run (the crates index repo is fs-crates; listed here as the registry owner)
- [ ] 21.12. Index workflow concurrency and the registry PR checks are tracked in _cross-repo.md (registry repo is named fs-crates in the notes)
- [ ] 21.12. Mandatory check after every tag of a registry crate (fs-types, fs-conformance, fs-records): check the index line in fs-crates (see its README) until the release observation step waits; run list in 9c/05
- [ ] 21.12. Old registry program cut RG (resolve) · Resolve the registry cut into its parts; part of the program cuts with a second reading. (started)
- [ ] 21.12. Program code size gate over limit · The program-code gate is over its limit (141 files, 11321 lines against 140 and 11267 measured); reduce the source, do not raise the limit. The header in this file names fs-registry
- [ ] 21.12. Registry has no Windows job card · The registry repository has no card for its Windows job
- [ ] 21.12. Registry index names the package fs-types, but the package is fs-kernel-types · the allowed-sources line must be checked before any index entry for 0.1.11
- [ ] 21.12. Registry program without surface · Program status line
- [ ] 21.12. Staging does not resolve sibling crates of the same tag · In the crate index staging, a crate does not find its sibling crates of the same tag (a run with components and interfaces in one batch fails); add a test for this case
- [ ] 21.12. Tag v0.0.2 local commit not on origin · the local tag v0.0.2 points at a commit never on origin; no release or registry entry exists, so nothing can be tied (decision needed)
