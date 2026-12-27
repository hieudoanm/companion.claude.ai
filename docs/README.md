# Claude Companion tools — Product Specification

Product strategy · Functional requirements · Architecture · Data model ·
Delivery roadmap

> This document is the product-strategy source. The normative implementation set
> is [`00`–`12`](#normative-documents). Where this document and the numbered
> documents disagree on implementation detail, the numbered documents govern.

## Normative documents

| #   | Document                                                 | Governs                                               |
| --- | -------------------------------------------------------- | ----------------------------------------------------- |
| 00  | [`00-overview.md`](00-overview.md)                       | Product vision and scope                              |
| 01  | [`01-requirements.md`](01-requirements.md)               | Functional/non-functional requirements                |
| 02  | [`02-features.md`](02-features.md)                       | User-visible behaviour                                |
| 03  | [`03-user-stories.md`](03-user-stories.md)               | User goals and acceptance scenarios                   |
| 04  | [`04-architecture.md`](04-architecture.md)               | Package boundaries, refresh flow, widget architecture |
| 05  | [`05-data-model.md`](05-data-model.md)                   | Usage windows, org resolution, storage keys           |
| 06  | [`06-api-specification.md`](06-api-specification.md)     | Claude usage API surface, extension storage contract  |
| 07  | [`07-ui-ux-design.md`](07-ui-ux-design.md)               | Widget, panel, in-page control UX                     |
| 08  | [`08-tech-stack.md`](08-tech-stack.md)                   | Allowed technologies and dependency policy            |
| 09  | [`09-testing-strategy.md`](09-testing-strategy.md)       | Test layers, fixtures, acceptance criteria            |
| 10  | [`10-implementation-plan.md`](10-implementation-plan.md) | Phased delivery plan                                  |
| 11  | [`11-deployment.md`](11-deployment.md)                   | CI, releases, GitHub Pages, packaging                 |
| 12  | [`12-operations.md`](12-operations.md)                   | Operations: monitoring, security, rollback            |

---

## 1. Product vision

A browser extension that shows your Claude plan usage — 5-hour session and
weekly windows — in a floating widget on claude.ai, plus a landing site with
download instructions.

## 2. Target users

| Persona     | Primary need                    | Desired outcome                 |
| ----------- | ------------------------------- | ------------------------------- |
| Claude user | See remaining quota at a glance | Always-visible usage widget     |
| Free user   | Understand why no stats appear  | Graceful "not available" notice |

## 3. Scope and priorities

- **P0** — Usage fetch/parse for paid windows, floating widget/control panel,
  MV2+MV3 builds.
- **P1** — Multi-org resolution, free-account notice, landing site.

## 4. Functional requirements

See [`01-requirements.md`](01-requirements.md).

## 5. User journeys

### Journey A — Glance at usage

1. Open claude.ai → widget pill shows `Claude · NN%`.
2. Click pill → panel lists 5-hour and weekly windows with reset times.

### Journey B — Free account

1. Widget shows `Claude · n/a`; panel explains usage stats aren't reported for
   the account.

## 6. Application surface

| Surface                        | Purpose                                             |
| ------------------------------ | --------------------------------------------------- |
| `packages/extensions/browsers` | MV2+MV3 extension: content script + floating widget |
| `packages/landing`             | Next.js static site → GitHub Pages                  |
| `crates/`                      | `claude-companion` Rust CLI — local LLM proxy       |

## 7. Technical architecture

See [`04-architecture.md`](04-architecture.md) .

## 8. Current implementation status

Extension implemented with multi-org fallback, envelope unwrapping, field
aliases, detailed parse diagnostics, and a graceful free-account notice;
coverage-enforced unit tests pass; landing site deployed. The `claude-companion`
Rust CLI (local OpenAI + Anthropic Messages proxy for free-tier providers, with
OpenCode and Claude Code setup generators) lives in `crates/`.

## 9. Non-functional requirements

See [`01-requirements.md`](01-requirements.md).

## 10. Design and UX

See [`07-ui-ux-design.md`](07-ui-ux-design.md).

## 11. Testing strategy

See [`09-testing-strategy.md`](09-testing-strategy.md).

## 12. Deployment

See [`11-deployment.md`](11-deployment.md) and
[`12-operations.md`](12-operations.md).

## 13. Contributing

See [`AGENTS.md`](../AGENTS.md).

## 14. License

See [LICENSE](../LICENSE) (MIT).
