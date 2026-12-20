# MediaX Commit & PR Convention

MediaX uses **Conventional Commits + Gitmoji** placed **after the colon** so commit history is colorful and readable **without breaking Google Release Please**.

```text
<type>(<scope>): <emoji> <description>
```

> **Important:** Never place emojis *before* the commit type (`✨ feat: ...`). Always keep `<type>` and optional `(<scope>)` / `!` at the start of the header.

## Commit Types & Emoji Mapping

| Type | Emoji | Purpose | Release Please Bump |
|---|---|---|---|
| `feat` | ✨ | New feature | Minor (`0.x.0`) |
| `fix` | 🐛 | Bug fix | Patch (`0.0.x`) |
| `perf` | ⚡ | Performance improvement | Patch (`0.0.x`) |
| `refactor` | ♻️ | Internal refactoring | None |
| `docs` | 📚 | Documentation only | None |
| `test` | 🧪 | Adding or updating tests | None |
| `build` | 🔧 | Build system & dependencies | None |
| `ci` | 🤖 | GitHub Actions / CI/CD | None |
| `style` | 🎨 | UI/code styling (no behavior change) | None |
| `chore` | 🧹 | Maintenance tasks | None |
| `revert` | ⏪ | Reverting a previous commit | Context-dependent |

### Security & Breaking Changes

- **Security fixes:** Do **not** use a custom `security:` type (it breaks default Release Please calculation). Use:
  - `fix(security): 🔒 resolve unsafe URL validation` *(patch bump)*
  - `feat(security): 🔒 add signed component manifest verification` *(minor bump)*
- **Breaking changes:** Append `!` before `: ` and optionally use `💥`:
  - `feat(core)!: 💥 drop legacy config format` *(major bump)*

## Recommended Scopes

`core`, `ui`, `player`, `audio`, `image`, `downloader`, `yt-dlp`, `ffmpeg`, `engines`, `queue`, `database`, `library`, `updater`, `dependencies`, `packaging`, `windows`, `linux`, `macos`, `android`, `docs`, `security`, `actions`.

Scopes must be lowercase (`[a-z0-9._-]+`).

## Examples

**Valid:**
- `feat(player): ✨ add MPV JSON IPC playback engine`
- `fix(queue): 🐛 prevent duplicate active URL collisions`
- `perf(database): ⚡ speed up history search queries`
- `docs(readme): 📚 improve Windows installation guide`
- `ci(actions): 🤖 validate PR titles against convention`
- `fix(security): 🔒 block private IP SSRF redirects`

**Invalid:**
- `✨ feat: add player` *(leading emoji breaks Release Please)*
- `fix:` *(missing description)*
- `update(ui): 🎨 tweak sidebar` *(unsupported type)*
- `feat(BAD SCOPE): ✨ test` *(invalid scope format)*
- `fix(queue): ✨ wrong emoji` *(emoji does not match type)*

## Automated Validation

- **Local hook:** `lefthook.yml` calls `python3 scripts/validate_commit.py --file {1}`.
- **GitHub Actions:** `.github/workflows/commit-convention.yml` runs `--self-test` and validates every PR title.
- **Bot compatibility:** Automated PRs from Release Please (`chore(main): release ...`) and Dependabot (`chore(deps): ...` / `build(deps): ...`) remain valid without emojis.
