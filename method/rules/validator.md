
## Validator

Run from the folder root:

- Windows: `./.health/bin/hr-validate.exe`
- Linux: `./.health/bin/hr-validate`

Optional flag `-person <id>`. Exit 0 = valid; 1 = violations, listed as `path:line: message`; 2 = validation could not run (for example, the folder was written by a newer version of the app: ask the user to update the app, and do not edit `.health/`).

A fix changes existing files: **Saving changes** says when the user's OK is needed first.

To fix violations: run the validator, fix each violation following the section that covers that file, and run it again until it exits 0. Never invent data to silence a violation; ask the user instead. Then present the summary of the fixes and follow **Saving changes**.
