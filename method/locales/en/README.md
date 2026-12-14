# Personal health record

This folder holds a personal health record in Markdown and CSV files. It was created by the health record app and is maintained by **your** AI agent (for example, Claude Desktop, Code tab), which follows the rules in [`AGENTS.md`](AGENTS.md). The app only shows the data; the agent does the writing, always after your OK.

> This record and the AI analyses **do not replace medical care**. Discuss any finding with your doctor.

## How to use

1. Open this folder in your AI agent with file access.
2. **Interview:** ask "let's fill in my health record". The agent asks questions in short blocks and shows a summary before saving.
3. **Import tests:** put the PDF or photo of the report in `inbox/` (or drag it onto the app) and ask "import the test from the inbox". The agent transcribes the values literally, shows a summary, and saves only after your OK.
4. **Analysis:** ask "analyze my tests". The analysis goes to `people/<id>/analyses/` and the suggestions show up in `actions.csv`.

The app has buttons that copy these requests ready to paste.

## Structure

| Path | Content |
|------|---------|
| `people/<id>/` | All of one person's data |
| `people/<id>/00-…07-*.md` | Clinical summary, personal data, past history, medications, allergies and vaccines, habits, measurements |
| `people/<id>/timeline.md` | Health events in chronological order |
| `people/<id>/exams/`, `visits/` | Tests (lab, imaging, other) and visits |
| `people/<id>/exams/labs/lab-results.csv` | One row per analyte per collection |
| `people/<id>/measurements.csv` | Weight, blood pressure, heart rate, etc. |
| `people/<id>/problems.csv` | Active problems and findings being monitored |
| `people/<id>/actions.csv` | To-dos and suggestions (tests, visits, screenings) |
| `people/<id>/analyses/` | Analyses written by the AI agent |
| `people/<id>/attachments/` | Original reports, never edited |
| `reference/` | List of analytes and measurements |
| `templates/` | Templates used by the agent |
| `inbox/` | Where to drop new reports |
| `.health/` | App settings, validator, and format reference |

The full file format is in [`.health/docs/format.md`](.health/docs/format.md).

## Validate

From the folder root:

```
./.health/bin/hr-validate.exe     (Windows)
./.health/bin/hr-validate         (Linux)
```

Exit 0 = all good; 1 = problems listed as `file:line: message`.

## Privacy

- Everything stays on this computer, in plain text, unencrypted. Back up this folder.
- What the AI agent reads is processed by the model provider during conversations.
- The app sends data nowhere; it only checks for updates (this can be turned off).
