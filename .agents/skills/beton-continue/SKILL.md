---
name: beton-continue
description: Resume previous Beton work from a local checkpoint, reconcile it with the current checkout or save a concise handoff before stopping.
---

# Beton continue

Read `games/AGENTS.md` from the repository root. Run commands from `games/` unless indicated otherwise. Replace GAME with the actual package name.

For continuation first run `node xtask.mjs resume` or `node xtask.mjs resume GAME`. Inspect Git status and relevant staged and unstaged diffs, including untracked files. Check the stored revision against HEAD. Matching revisions can still have different local changes.

Read `CONTINUE.md` when relevant and use `node xtask.mjs context GAME` for the target. If there is no local checkpoint, recover context from the current diff, project notes and recent commits. Resolve conflicting scope with the user. Follow the latest request and preserve unrelated edits. A checkpoint alone does not authorize publication.

Continue the next approved task and verify it. At a milestone save `node xtask.mjs handoff GAME "Scope" "Done" "Checks" "Next" "Pending"` with actual values. Each quoted field allows 600 UTF-8 bytes. Exclude secrets, logs and source dumps. Confirm with resume. Checkpoints stay local to this checkout.
