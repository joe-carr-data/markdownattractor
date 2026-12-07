# Codex review — no console window on Windows while indexing (PR #151)

| | |
|---|---|
| Date | 2026-12-07 |
| Scope | `git diff f4af655..HEAD -- crates/` and `Cargo.lock` on `fix/windows-hidden-console` |
| Reviewer | Codex CLI, `gpt-6.2-astra`, fresh thread `01a24ffe-63a0-7772-868a-1d1e487afeac`, read-only. It reviewed by inspection only; nothing was built for Windows |
| Triaged by | Claude, same day |
| Outcome | 2 findings (both Low): 1 accepted, 1 deferred. No functional blocker |

## Findings and triage

1. **Low: comments overstated the reach of the flag.** The daemon comment implied `claude` and `git` inherit its console; in fact each passes `CREATE_NO_WINDOW` and gets its own windowless console, and only an unflagged child inherits. The constant's doc said "every console program mda starts", but `doctor`'s `claude --version` probe (run from a terminal) is unflagged. **Accepted:** both comments narrowed to the three background spawns. Codex found no unflagged spawn reachable from the daemon or the MCP server.
2. **Low: no test would catch the window returning.** The MCP test checks that the daemon is shared, not that it has a console. Codex proposed a Windows-only probe: launch `mda mcp --start` from a console-less parent, require `AttachConsole(daemon_pid)` to succeed, which fails for a `DETACHED_PROCESS` daemon, then check that the console window is invisible. Run the same probe in stand-in `claude.exe` and `git.exe` binaries. **Deferred** to a follow-up issue: it needs new `windows-sys` features and helper binaries, and a manual check on the owner's Windows machine covers this release.

Also confirmed:
- `CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP` is a valid combination, and Ctrl-C or closing the console in the starting terminal does not reach the daemon.
- The stdio redirection and `make_std_handles_non_inheritable` are unaffected, and a launch from a client with no console (Claude Desktop) still works.
- tokio 1.54.1 has `Command::creation_flags` on Windows.
- The only change in `Cargo.lock` is `serde_json` 1.0.151 → 1.0.157.
