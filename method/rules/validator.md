
## Validator

Run from the folder root:

- Windows: `./.health/bin/hr-validate.exe`
- Linux: `./.health/bin/hr-validate`

Optional flag `-person <id>`. Exit 0 = valid; 1 = violations, listed as `path:line: message`; 2 = validation could not run (for example, the folder was written by a newer version of the app: ask the user to update the app, and do not edit `.health/`).
