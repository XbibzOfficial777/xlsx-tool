# Security Policy

## Supported versions

Only the latest release receives security fixes.

## Reporting a vulnerability

Please do not open a public issue for security problems. Use GitHub's private vulnerability reporting on this repository (**Security → Report a vulnerability**) so the report stays private until a fix is ready.

Never include real API keys, credentials, or confidential workbooks in a report. A minimal synthetic reproduction is ideal.

## Handling your data

- `xlsxrefine inspect` runs fully offline.
- AI commands send workbook metadata and bounded cell slices to the provider you configure.
- API keys are stored locally with restricted permissions on desktop and encrypted storage on Android.
