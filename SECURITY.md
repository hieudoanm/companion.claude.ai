# Security policy

## Supported versions

The `master` branch and the rolling `latest` GitHub Release are supported. Security fixes are applied to the default branch first.

## Reporting a vulnerability

Do not disclose security vulnerabilities in public GitHub issues.

Please report privately through GitHub's private security advisory workflow for
this repository when available, or contact the maintainer through the channels
listed on <https://github.com/hieudoanm>.

Include reproduction steps, affected versions or commits, platform details, and
any relevant logs with secrets and personal data removed.

## Security posture

The extension is designed around these constraints:

- no remote code execution — all logic ships inside the extension package;
- no analytics, tracking or telemetry;
- the minimum set of browser permissions needed for the documented features;
- content scripts stay passive observers except for documented, user-triggered
  actions;
- no data leaves the browser except requests the user explicitly initiates
  against the sites the extension is a companion for.

## Sensitive areas

Extra review is required for changes involving:

- new host or browser permissions in the manifests;
- message passing between content scripts, background workers and pages;
- downloads and file-system writes (filenames must be sanitised);
- injection or modification of page content;
- dependency updates and build tooling (supply chain).
