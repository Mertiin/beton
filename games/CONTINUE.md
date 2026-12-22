# Resume the Beton AI kit

Reply in English unless asked otherwise. Keep technical files in English. See BETON-AI-PLAN.md. Approval covers E1 read-only inspection and E2 fixed stepping with typed input. Keep all work local on Windows. Do not change Ubuntu or GitHub. New engine scope needs approval. No push or deployment.

Use the original writable checkout. From games run node xtask.mjs resume, inspect git status and review relevant diffs. The latest local checkpoint supersedes this note. Preserve unrelated work and untracked sources. Keep node xtask.mjs as the entry point.

E1, E2 and the three workflow changes are installed locally. Do not reapply the patches. Run node editor/xtask/prepare-ci.mjs to check the workflow installation and see editor/xtask/README.md for the E1 check and the two manual GitHub gate checks. For a new verification run, use the local checkout instructions in editor/xtask/README.md. Validate Windows, Linux and failure behavior before making checks required. Do not dispatch deployment workflows.
