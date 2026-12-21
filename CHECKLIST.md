# Open work – fs-registry

These are the open items for this repo, moved here from the central checklist on 10.12.2026.

- [ ] 08.12. program-code gate: fs-registry is over its limit (source 141 files / 11321 lines, limit at the measured state 140/11267) - reduce the source, do not raise the limit
- [ ] 21.12. Channel takes new packages automatically · A new package should join the channel and index automatically (only that package and the index change); the approval click per run stays.
- [ ] 21.12. Dissolve fs-registry into the other programs after RG-H · Decided yes; the work waits for the RG-H fix.
- [ ] 21.12. Index run of fs-crates red · The semver baseline failed because cargo read the config from the working directory; the fix is on the release tool main; still open: pin it in fs-crates, rerun the index, and show a green run. (started)
- [ ] 21.12. Merge order for allowed sources: row before tag or tag before row · Needs a real check mode in the crate index and a trial run on a small repo first. (decision needed)
- [ ] 21.12. Move crates into the registry fs-crates · Dependents switch from git tag to registry version in one wave per crate; automatic lock refresh as a bot wave; until then pin waves.
- [ ] 21.12. Registry replaces a manifest silently on a name clash (RG-H, security, immediate) · A program registering under an existing name replaces the manifest silently; the only check is "same system user" (registry.rs:123-128, listen.rs:33-36).
