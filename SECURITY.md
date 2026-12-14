# Security Policy

Unchoke inspects a developer's machine. That makes its own security
posture part of the product:

- Scans are read-only and run without admin rights.
- The core makes no network calls and collects no telemetry.
- Personal files, credentials and `.env` files are never read.

## Reporting a vulnerability

If you find a security issue — for example a scanner that follows a
junction into personal folders, or a path that could be tricked into
reporting the wrong thing as reclaimable — please report it privately
through GitHub's "Report a vulnerability" flow on this repository
(Security tab), rather than opening a public issue.

You can expect an acknowledgement within a few days. Fixes for
confirmed issues ship in a patch release, credited in the changelog
unless you prefer otherwise.

## Supported versions

The latest release is supported. Older versions receive fixes only
for critical safety issues.
