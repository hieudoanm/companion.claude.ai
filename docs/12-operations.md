# 12 — Operations

- **API drift is the main risk:** Claude's usage schema changes unpredictably
  (window keys are already codenames). Parse errors carry shape diagnostics —
  use them to update `usage.ts` mappings.
- **Org resolution:** prefer `chat`-capable orgs; API-console orgs return
  all-null windows silently. The `lastActiveOrg` cookie is the fallback.
- **Free accounts** legitimately return null windows — the notice path is
  expected behaviour, not a bug.
- **Release naming:** `claude-companion-v{2,3}` artifact names must stay in sync
  across Makefile, install scripts, and landing downloads page.
- **Rollback:** extension users load a previous dist/ or release artifact; no
  server-side state.

---

## Build & package

```bash
pnpm install
pnpm --filter @companion.claude.ai/browser build     # dist/v2 + dist/v3
pnpm --filter @companion.claude.ai/browser package   # + download/*.zip|*.xpi|*.crx
pnpm typecheck && pnpm lint && pnpm test && pnpm build
```

## Release artifact contract

`claude-companion-v{2,3}.{zip,xpi,crx}` — referenced by the Makefile,
`scripts/install*.sh`, and `packages/landing` downloads page. Rename all three
together or installs break.

`cli-claude-companion-<target-triple>[.exe]` — Rust CLI binaries built by the
`cli-build` matrix and shipped in the same `latest` release; referenced by
`scripts/install.sh --cli`, `RELEASE.md`, and the landing downloads page. The
`/v1/messages` Anthropic and `/v1/responses` OpenAI endpoints are translated to
Chat Completions upstream in `crates/claude-companion-core/src/anthropic.rs` and
`responses.rs` — they always buffer upstream replies (non-streaming) and re-emit
the client's SSE format, so failover/benching stays identical to
`/v1/chat/completions`.

## Debugging

- Widget issues: check the content-script console — logs are prefixed
  `[CLAUDE]`; parse errors include payload shape.
- "n/a" on paid plans: verify the resolved org has `chat` capability; check
  `orgs tried` count in diagnostics.
- API changes: update window-key mappings and field aliases in
  `src/features/usage-widget/usage.ts`; tests use fixture payloads — add the new
  shape there.

## Security

- Host permissions limited to `claude.ai`/`*.claude.ai`.
- Uses the user's existing session — no credentials stored or transmitted
  anywhere but Claude's own endpoints.
