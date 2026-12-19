# CONTRIBUTING.md

Thanks for considering a contribution to MediaX.

## Ground rules

1. **No fake functionality.** Every button must do something real; progress must come from the actual engine output. This is the project's cardinal rule.
2. **No DRM circumvention, paywall bypass or access-control evasion** will be accepted, in any form.
3. Business logic belongs in `mediax-core` (with tests). The app crate wires the UI to it.
4. Keep platform adapters separate: `platform/windows.rs`, `platform/linux.rs`, `platform/macos.rs`, `platform/android.rs`. Don't hardcode binary locations.
5. Don't remove working features. Extend or refactor instead.

## Development workflow

```bash
cargo fmt --all                  # formatting is CI-enforced
cargo clippy -p mediax-core --all-targets -- -D warnings
cargo clippy -p mediax-app --all-targets -- -D warnings
cargo test -p mediax-core        # all tests must pass
```

- Every new module in `mediax-core` ships with unit tests (see existing modules for the pattern: pure logic + `#[cfg(test)]` inline tests).
- Engine command builders must return argument arrays and have tests asserting the exact strings.
- Progress parsing must only accept structured JSON lines — no terminal-text scraping.

## Commits and PRs

- Conventional-ish subjects: `feat:`, `fix:`, `docs:`, `refactor:`, `ci:`, `test:`.
- One logical change per PR; describe what you tested and on which platform.
- CI runs fmt, clippy, tests, a Linux build and the Android APK build. All must be green before review proceeds.

## Adding a platform feature

- Check `platform/<os>.rs` first; expose the capability through the shared `desktop.rs` dispatch or, for Android-only behavior, the `android.rs` adapter.
- Features that cannot work on a platform must be *disabled with an explanation*, never silently absent or faked (see `ANDROID_UNAVAILABLE_FEATURES`).

## Reporting bugs

Include: app version (`diag-version` on the Diagnostics page), OS, the Diagnostics dependency table, and the relevant tail of `<data-dir>/logs/app.log`. Redact private URLs if needed.

## Security issues

Use GitHub Security Advisories (private) — see SECURITY.md.
