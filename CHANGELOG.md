# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.2.12] — 2026-12-07

### Fixed

- **Windows: indexing no longer opens a console window per summary.** The daemon started with no console at all, so every `claude.exe` (Claude subscription backend) and `git.exe` it ran got a new, visible window. The daemon now starts with a hidden console of its own, and `claude` and `git` are started with `CREATE_NO_WINDOW` too.

### Security

- `serde_json` 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650), `cookie` 0.18.3 (RUSTSEC-2026-0594; mda sets no cookies), and `pin-project-lite` 0.2.19 (0.2.17 was yanked).

## [0.2.11] — 2026-11-23

### Security

- **A repository can no longer choose where your API key goes.** A `.markdownattractor/config.toml` inside a checked-out folder could set `api_base_url` or `api_key_env` and have the daemon send your key, or another environment variable, to its own server. A non-default value is now refused unless your own environment names it (`MDA_API_BASE_URL`, `MDA_API_KEY_ENV`). Found by the Codex review of ADR-0012.
- `url` 2.5.9 (stack overflow in `Url::origin` on nested `blob:` URLs).

### Added

- **`mda mcp --start`**: starts the indexer for the folder before serving, for MCP clients outside Claude Code. Each release also carries an MCP bundle (`markdownattractor-mcp-<version>.mcpb`) and is listed in the official MCP Registry as `io.github.joe-carr-data/markdownattractor` (ADR-0012).
- A code of conduct (Contributor Covenant 2.1), a feature-request issue template, and a link from new issues to GitHub Discussions for questions.

### Changed

- `SECURITY.md` names the current summarization paths (your Anthropic key by default, a local model, or the opt-in `claude -p`).

- **README: the benchmark guarantee shows the highlights.** The generated headline-claims table (`scripts/eval/t6.sh readme-row`, checked by `make check`) now lives on `docs/benchmarks.md` only; the README bullet names the 3.18×, 1.7 s and 98 % results and links the page. Every number and its method are unchanged.

## [0.2.10] — 2026-11-19

### Changed

- **The Claude subscription backend is documented.** `mda backend claude-cli --i-accept-the-policy` (your own signed-in `claude` writes the cards) is now in the README next to `api` and `local`, and its message states Anthropic's current terms: your own unmodified Claude Code with your own plan, counted against the plan's usage limits, which assume ordinary individual use. Still opt-in; `api` stays the default (ADR-0010).

### Fixed

- **`mda backend` no longer resets other settings when it repairs a config.** A config naming `claude-cli` without the acknowledgement was replaced by the defaults (losing, for example, a daily token budget) when the backend was switched; the other settings are now kept.

## [0.2.9] — 2026-11-18

### Fixed

- **Search without a key ranked empty headings above real matches.** A folder with no model has cards only for its heading-only sections (written without a model), and the default search fused their card and vector lists with the raw text, so an empty heading could collect two contributions where a real match in a body got one. On the 60 questions of the demo corpus the expected section was in the top five for 20 of them, against 49 with `--raw`. A folder in which no model has written a card is now searched on its raw text alone, so the default equals `--raw` there (49 of 60 by the same count); `mda explain` says so. Folders with model-written cards are unaffected.

## [0.2.8] — 2026-11-18

### Fixed

- **A daemon left running by an older version is now named.** `mda start` (when a daemon already answers), `mda status` and `mda doctor` say when the running daemon is another version than the command. An older daemon gets the restart command, spelled with its folder; a newer one gets the advice to update instead, so an old session does not put an old daemon back. Since 0.2.7 each plugin version has its own binary, so a daemon can outlive an update.
- **`mda status | head -1` printed a panic.** When the reader of a command's output goes away, the command now stops quietly (exit status 141, as a shell expects) instead of reporting "failed printing to stdout: Broken pipe" with a backtrace hint.

### Security

- **Three advisories in the network stack are closed** by taking the patched releases of `quinn-proto` (0.11.19: RUSTSEC-2026-0523, RUSTSEC-2026-0524) and `quinn-udp` (0.5.16: RUSTSEC-2026-0538), and of `rustix` (1.1.6: RUSTSEC-2026-0486, unsound). Lockfile only; no code change.

### Not shipped

- **Change-impact review did not pass its evaluation and is not released.** On the development half of the evaluation `mda check` was right about 51 % of its alerts, against 87 % for a plain agent with file search and git, and found fewer of the labelled documents at a higher cost (`docs/benchmarks.md` § Change-impact review). The command remains in the binary, hidden from `--help` and unannounced.

### Internal

- `mda check` (experimental, hidden): when not every pair can be judged, every change gets one pair before any gets a second, the pairs whose shared replaced wording is rarest first, and a pair that repeats an earlier one (the same other section for the same replaced wording) last. A replacement that only changes capitals counts as a replacement; a quote that stands several times is settled on the changed line or, for a phrase, at its first place. The output cap of a judgment is 1,500 tokens (700 rejected valid answers on `claude-cli`). From the first development-half run of the evaluation.
- `mda check [--since <revision>]` exists as an experimental command, hidden from `--help` and not announced: it has not been evaluated yet (ADR-0009; plan 2026-11-v0.3, Phase C). It compares the working files with a commit, and names other sections that are possibly out of date, with both passages.
- Groundwork for change-impact review (ADR-0009): the judgment of one pair — the prompt, the answer's schema, and the rule that an alert is shown only when each of its quotes is found in exactly one place of its source, rendered as the source's own text.

## [0.2.7] — 2026-11-18

### Fixed

- **A session on an older copy of the plugin put its older binary back.** All plugin versions shared one file, `bin/mda`, and every session start (including the one after a compaction) installed the version of the plugin copy that session had loaded. An open session from before an update therefore replaced the new binary with the old one, and the updated plugin then ran it. The binary's file name now carries the version (`bin/mda-<version>`): each plugin version installs and runs its own, and binaries of other versions unused for two weeks are removed. The old `bin/mda` is left in place; it can be deleted.
- **`mda start` no longer starts a first index on the home folder (or the top of the filesystem) just because the shell was there.** It says so and asks for a project folder or an explicit `mda start <path>`. An index that already exists there keeps working.

### Internal

- Groundwork for change-impact review (ADR-0009, not yet a command): the step that picks which other sections a change is compared against, from the raw full-text index and the documents' links, with caps and counts. No schema change.

## [0.2.6] — 2026-11-17

The fixes of 0.2.5, published. 0.2.5 was tagged, but its release build stopped at its own install check and published no binaries: the check ran the session-start hook with a data folder whose name the 0.2.5 hook no longer trusts (the fix for the wrong data folder). The check now uses a folder named for the plugin. Nothing else changed.

## [0.2.5] — 2026-11-17

A fix release. For users: the plugin keeps to its own data folder, `--in` takes an absolute path, `doctor` agrees with `start` about which index a folder uses, and git is never allowed to start a program or a download while mda reads history.

### Fixed
- `mda search --in` (and the MCP `path_prefix`) accepts an absolute path and makes it relative to the indexed root; a path outside the root is an error that names both, where it used to return no hits and no message. A relative path that exists below the current folder but not below the root is read from the current folder. With no hits under a filter, the output says which folder was searched.
- `mda doctor` checks the same root as every other command: the nearest folder at or above the current one that holds an index. Run inside a project below a wider index it used to say "not initialised" while `mda start` attached to that wider index. `doctor` and `start` now say when the index they use sits above the current folder, and that `--root .` uses the folder itself.
- The plugin's launcher and session-start hook use `CLAUDE_PLUGIN_DATA` only when it is this plugin's own directory. A shell started by Claude Code's Bash tool can carry another plugin's value; `mda` then looked for its binary there ("mda binary not found" on 0.2.3) and, since 0.2.4, downloaded the binary and the embedding model into that other plugin's folder.
- **Git calls start nothing the repository's configuration names.** The dating pass ran `git blame` without `--no-textconv`, so a textconv program configured for a file would be started during dating (0.2.0 to 0.2.4). Every git call now also turns off the fsmonitor hook and every transport (a partial clone no longer fetches a missing object on demand; such a file falls back to file times), and no call compares against the working tree through git, which would run clean filters. Found in review of the `mda check` groundwork; a repository's `.git/config` is local and is not set by cloning.

### Added
- Internal: backends answer a second kind of call, a schema-constrained request with the caller's own system prompt (`Backend::structured`, ADR-0009), on `api`, `local`, `claude-cli`, the mock and the unavailable backend. Its result carries the usage the backend reported whatever the outcome. Nothing user-visible uses it yet; it is the first part of `mda check`.
- Internal: the unit of a change-impact review (`mda_core::impact`): a file's sections paired before and after (unchanged content first, then unique heading paths; renamed, moved and repeated headings are reported as not reviewed, never guessed), the search terms of a change with the replaced wording first, and the git calls for a comparison against a revision (`resolve_commit`, `changed_since`, `blobs_of_files`, `blob`).

## [0.2.4] — 2026-11-17

A fix release. For users: the plugin no longer fails with "mda binary not found" when its server starts before the download has finished.

### Fixed
- The plugin's launcher fetches a missing binary itself, once, instead of failing with "mda binary not found": on a first session the MCP server can start before the session-start hook has downloaded the binary. The download's messages go to stderr, so an MCP connection on stdout stays clean; `MDA_NO_FETCH=1` turns the fetch off.

## [0.2.3] — 2026-11-17

For users: mda works before you set an API key. Search runs on the raw text from the first minute; cards are an upgrade you can add later.

### Changed
- **A first run needs no key.** `mda start` without a summarization backend says in one note that search works on the raw text and that cards are off, and names the upgrade; the daemon no longer tries, fails and backs off every few seconds, and its log holds no error. `mda status` shows `cards off` (`daemon.summaries_off` in `--json`). `mda doctor` reports a missing API key as a warning and exits 0. `mda index` without a daemon no longer fails without a key (`cards_off` in `--json`). The README and the MCP clients guide lead with this path.

### Added
- `scripts/dev/first-run.sh`: the first-run gate, scripted and timed — from the bootstrap hook's download to a useful search hit on the demo corpus with no credentials, in under two minutes.

## [0.2.2] — 2026-11-16

For users: Claude now answers from the lines it opened and puts the file and line range next to each claim; search hits say whether a date comes from git or from the file.

### Changed
- **The answer contract.** The MCP server's instructions and the search-first skill now tell the client to take each claim from opened lines (a card is a pointer, not a source), to put the file and line range next to each claim, to give a date from the index as the index's "last changed" with its source, to say nothing about a section it did not open, and to answer what was asked and stop. This changes how agents answer; the published benchmark tables describe the instructions before it.
- Search hits (CLI `--json` and MCP) carry `updated_source` (`git` or `filesystem`); `mda open` returns and prints the section's last-changed date and its source.

### Fixed
- `mda status` no longer reports documents as "waiting" for git times in a folder that is not a git repository.

## [0.2.1] — 2026-11-15

A fix release. For users: `mda watch` no longer stops after the first save, and there is a setup guide for MCP clients other than Claude Code.

### Added
- A setup guide for other MCP clients (`docs/guides/mcp-clients.md`): Codex CLI (verified end to end), Gemini CLI (connection verified), Claude Desktop, Cursor and opencode (not yet verified), with a manual install of the release binary.
- `scripts/dev/funnel.sh`: records GitHub traffic, stars and release downloads to a local file, for reading a launch without telemetry.

### Fixed
- `mda watch` stopped with `json error: u128 is not supported` at the first embedding pass after a save (v0.2.0): the event's duration was a 128-bit number, which serde cannot read back through the event enum. It is a 64-bit number now; the wire format is unchanged.

## [0.2.0] — 2026-11-10

The first release since the benchmark programme. For users: document and section times now come from git history where git can vouch for them, search no longer down-weights old documents, `.mdx` files are indexed, Claude gets a leaner search payload, and the plugin's MCP server is declared in the plugin manifest. The store migrates to schema v4 on first open. The benchmark harness and its six published tables (`docs/benchmarks.md`) are part of this release's history; none of them changes how the plugin behaves.

### Added
- **Times from git history** (ADR-0008; `docs/design/search.md`). In a full clone, a document's created and changed times and each section's changed time come from git (authored time: `git log --follow` for the document, `git blame` for a section's lines) for every file that is committed and byte-identical to `HEAD`; folders without git, shallow clones, untracked or edited files and CRLF or filtered files keep filesystem times. Each time records its source: `mda card` prints `(git)` or `(file time)`, `mda_card` carries `updated_source`, `mda status` and `mda index` report how many documents were dated. Dating runs after indexing (`mda index`) and in the daemon's background task (after changes and when a new commit appears), never on the save path, never under `MDA_NOW`. New config key `time_source` (`auto`, `filesystem`). Store schema v4 (additive; existing stores migrate on open and are dated by the first pass). A section now keeps its time across an edit only when its content is unique in the document.
- **`mda eval --compare <label> <baseline results.json> <candidate results.json>`** (benchmark plan §3, 2026-09-24 amendment): a paired comparison of two archived runs, repeated per project: wins, losses, ties, the unrounded differences and descriptive 95% intervals from a within-project paired bootstrap (`--draws`, `--seed`; SplitMix64, so the draws are identical on every platform), with the objective (mean over projects) resampled jointly. `scripts/eval/tune.sh explore` runs the post-stop candidates against the unchanged baseline, information only, and refuses adoption.
- **Search tuning keys in `config.toml`** (benchmark M3, execution plan §3): `search_rrf_k` (60), `search_raw_weight` (1.0), `search_questions_weight` (2.0), `search_and_stopwords` (off) and `embedding_text` (`v1`, `questions-first`, `with-entities`; a variant changes the vector model id so the cards are re-embedded and never mixed). Defaults unchanged; `docs/design/search.md`. `scripts/eval/tune.sh` runs the greedy loop and writes `evals/results/docsqa/TUNING.md`.
- **`mda eval --dataset docsqa`** (benchmark plan B0/B2): the DocsQA-Repo adapter. Loads a project from a `docsqa-data` checkout, maps its page labels to repository paths, reports ingestion coverage (labels indexed, questions excluded for image-derived evidence or missing pages), assigns a seeded dev/test/holdout split, and scores success@5, MRR@5 and nDCG@10 at page granularity for the raw, carded and hybrid configurations; `--out` writes `coverage.json`, `split.json`, `results.json`. Metrics, coverage and the split live in `mda_core::eval`.
- **`.mdx` ingestion** (`docs/design/ingestion.md`). The walker accepts `.mdx`; the parser excludes a leading block of `import`/`export` statements from sections the way it excludes front matter, keeps a heading that sits inside a JSX or HTML block without a blank line before it (CommonMark would swallow it), and falls back for the document title to front matter `title:` (YAML or TOML) and then to `export const title = "…"`. JSX, expressions and template tags stay as text. Search snippets skip markup-only lines. Checked on the four DocsQA-Repo corpora at their pinned commits: every heading kept, every page titled except partials. The search-first skill and the nudge hook cover `.mdx` too.
- **Benchmark M9 — T6 published, the page by axis, the README numbers row** (`docs/benchmarks.md` § T6; runbook §7.6; plan `docs/plans/2026-10-m9-t6-page-readme.md`): `scripts/eval/t6.sh setup|denylist|index|cards|arms|candidates|questions|pilot|calibration|freeze|preflight|run|status|grade|panel|analysis|archive|export-private|leak-scan|table|readme-row|teardown` — the T2 method on our own corpora (the golden set, this repository's `docs/`, one private corpus as supporting evidence) with synthetic questions (a seeded draw over documents then sections, a Sonnet writer with deterministic refusals, Fable + Astra validation in two blind calls per member, one counted question per page), the T6 rubric adaptation (`T2_RUBRIC=t6`: required facts with the section as evidence) and resolver (`scripts/eval/t6_resolve.py`: canonical containment in the copy and membership in the frozen inventory), a development pilot and a frozen calibration record, a private freeze with a salted content commitment whose digest the public freeze reads, allowlisted private exports through a field-specific typed schema (`scripts/eval/t6_private_export.py`, `scripts/eval/tests/own-private-schema.sh`) and a one-pass leak scan of every proposed change against a private denylist (`scripts/eval/t6_scan.py`); `mda eval --root <copy> --cards|--export-cards` (the own-corpus card path); the companion renderer `scripts/eval/t6_report.py`; `scripts/eval/tests/page-blocks.sh` (every pre-restructure generated block of the page byte-identical; the README row equals `t6.sh readme-row`) in `make check`. Result: 192 + 300 + 300 answers, none failed; every quality gate passes for every pair on the public corpora (mda vs grep on `docs/` +0.28, interval excluding zero), and **the grounding gate fails everywhere, so no savings are claimed** — on the golden set mda's own embellished claims (0.90 against 0.98), on `docs/` mostly unresolved bare-token citations (a mentioned file extension, a file named outside the corpus) for every arm alike, with unsupported claims the rest — counting those rows as grounded would still leave three of four arms below 95% (0.79–0.83 as measured); on the private corpus unsupported claims (0.71–0.93). mda reads the fewest source tokens on `docs/` and the private corpus and more than grep on the 32-file golden set; Astra again grades below Sonnet and Fable. Codex: pre-mortem (22 findings), six harness passes (76), publication check.
- **Benchmark M8 — T5 published** (`docs/benchmarks.md` § T5; runbook §7.5; ADR-0006): `mda_core::clock` — the test-only `MDA_NOW` override (an RFC 3339 instant or a date, read once, malformed fails `Engine::open` closed; the daemon refuses to run under it and `mda index` refuses to delegate to a running daemon under it; every stored timestamp, event, tombstone and the `file_times` fallback go through it); `mda eval --replay-analysis <grades.jsonl> --manifest <manifest.json> --mda-arm <arm> --comparators <a,b,c>` (per-question medians over runs with missing or failed runs as 0, a seeded paired bootstrap per pair and metric, the "correct with less effort" claim only under the preregistered criterion with its eligibility rules); `scripts/eval/t5.sh setup|questions|replay|validate|arms|preflight|run|status|grade|analysis|table|redo` (first-parent daily steps from committer dates, tree-diff step lists and questions, inline replay under `MDA_NOW` with a binary-hash and reused-clone guard, two-way validation bound to the store that mirrors the walker, copies pinned to the revision, a declared accepted-probe-failure exception, fixed counted-run parameters, structured answers and deterministic grading, a table rendered from the analyses); the `git` arm and the `mda-index` companion in `lib.sh` with `ARM_WITH_GIT=1`; the T5 block of `freeze.sh`; `t4.sh purge` keeps superseded rows under `superseded/`. Result: no pair earns the claim on either project (every arm, mda included, opens git first; mda consults its index on top and makes one more median tool call); Tailwind correctness intervals all include zero, on Prisma mda's point estimate is above git's and qmd's (only the qmd interval excludes zero) and below graphify's; disclosed freeze chronology (six versions, all harness-only, every counted row after the last).
- **Benchmark M7 — T4 published** (`docs/benchmarks.md` § T4; runbook §7.4): `scripts/eval/t4.sh setup|status|preflight|run|table|purge|teardown` (working copies per arm, the mda daemon on its copy, qmd's own index, the Haiku graphify copy, a seeded edit plan, endpoints raw/card/answer timed from the save with 1 s polling and a 300 s timeout, update triggers timed, activation probes through `probe.sh` on the copies), `lib.sh arm_launch` working-copy overrides, the T4 freeze block (mutable state under Runtime); `t3.sh` prints MiB and labels the reconstruction step.
- **Benchmark M6 — T2 and T3 published** (`docs/benchmarks.md` § T2, § T3; runbook §7.2, §7.3): the T2 freeze block in `freeze.sh`, `t2.sh preflight` (freeze check, sample hashes, probes) and `hash-sample` (committed samples as ids and hashes, texts materialised from the dataset), the grounding rubric as amended (factual claims about the product), `scripts/eval/t3.sh sizes|table` (the first-build cost table from the committed records and measured artifact sizes).
- **Benchmark M5 — the T2 answer-quality harness** (runbook §5c): `mda eval --export-questions` (seeded, category-stratified sample with the dataset's reference answers), `mda eval --analysis` (plan §2.5 / rule 0.4: question medians with failed runs as 0, a 10,000-draw paired bootstrap per comparator, the three gates, savings only where they pass, a completed-only view that never gates), `scripts/eval/t2.sh` (manifest before the loop, resumable row files, bounded concurrency, timeouts and retries recorded, exact per-turn tokens from the stream's `message_delta` events, Sonnet grading and a grounding check against the whole cited pages), `scripts/eval/panel.sh` (Fable through `claude -p`, Astra through `codex exec`: blind re-grading with rule-0.8 resolution and agreement; card audit), `lib.sh arm_launch` shared by the probe and the runner, and the failure-matrix test in `make check`.
- **Benchmark M4 — T1 published** (`docs/benchmarks.md` § T1; runbook §7.1): `mda eval --interval <results.json>` (per-run 95% bootstrap intervals of success@5, MRR@5, nDCG@10), `--candidate-run` for `--compare`; `scripts/eval/t1.sh run|latency|table|latency-table|target|lose|archive` (resumable test-split runs under a final freeze, attempts kept, manifests, driver rows and request templates archived); table-aware `preflight.sh` / `freeze.sh` (`T1/FROZEN.md`, selection and interval lines, BM25-over-files table fingerprints, every arm record required); `pool.sh` with `TABLE=T1`, the Astra judge through `codex exec --output-schema`, a named panel with complete-pair and agreement accounting, per-arm results with intervals; eligibility decided on the dataset's original labels only.
- **Benchmark M2** (execution plan §5): the competitor arms. `scripts/eval/arms/qmd.sh` (qmd 2.8.3: one index per project with the MDX mask, MCP `query` in full, no-rerank and lex-only modes through the `mcp_time` client), `scripts/eval/arms/graphify.sh` (graphify 0.9.66 built headlessly on a checkout copy with its own skill and hooks, `graphify` and `graphify-haiku` configurations, completion decided from the process, partial graphs quarantined, per-model usage recorded, graphs archived), `scripts/eval/bm25-files.sh` (the whole-page FTS5 control), `crates/mda-cli/examples/mcp_time.rs` + `scripts/eval/mcp-time.sh` (one MCP client for every arm's latency and results). Probes for five arms; the preflight requires them for every tool-driven frozen arm, checks artifact identity and regenerates every external-arm result. Development rows for every arm on the four DocsQA projects on `docs/benchmarks.md`; runbook §4c.
- **Benchmark M1** (execution plan §5): `mda eval --dataset docsqa --export-cards <file>` writes a corpus's cards as `{"<section_hash>": <SectionSummary>}` plus a provenance sidecar, and `--arm-output <jsonl>` scores an external arm's ranked paths with the same page rule and metrics as the store's rows (`missing` and `unknown` ids listed, no latency column). The report carries `card_coverage` (every section carded or not). `scripts/eval/freeze.sh` writes and checks `FROZEN.md`; `scripts/eval/preflight.sh` runs the machine-checked preflight (frozen inputs, binary, model files, store completeness, exact regeneration, reconstruction from the committed cards, coverage per arm, three activation probes per arm through `scripts/eval/probe.sh`); `scripts/eval/table.sh` renders the DocsQA table from the raw results. The four DocsQA corpora's cards are committed under `evals/results/docsqa/` with `model.sha`. After the Codex review (`docs/reviews/codex/2026-09-23-bench-m1.md`): `results.json` archives every question's first ten distinct pages (`pages`, was `top` with five) so the metrics regenerate from the file; the preflight's `passed` needs a completed run and every required check; `model.sha` lists the snapshot links the loader opens; a probe counts only a successful tool result.

### Changed
- **The recency prior is off by default** (ADR-0007). Search no longer down-weights old sections; set `search_recency_half_life_days` in `config.toml` to restore a prior. On the golden set with realistic file ages a 30-day prior cut hybrid MRR from 0.853 to 0.629. The published retrieval tables (T1) already ran without it; fresh agent runs with a new binary search without it and can rank differently from the published runs (T5's replay had historical file times).
- **Leaner `mda_search` payload over MCP** (benchmark plan B0b). Default `k` is 5 (was 8); each hit keeps the CLI's field names but drops the ranking diagnostics (`score`, `vector`, `vector_score`, `title`), sends `snippet` only when the section has no card, `pending` only when true, `updated_at` to the second, and the OR-fallback flag once as `partial`. The CLI `--json` shape is unchanged. Numbers in `docs/benchmarks.md`.
- `scripts/eval/grade.sh` grades through `claude -p` with a JSON schema instead of the Messages API (no API key in `evals/`); an answer with no grade is reported as ungraded, never as zero; medians are conventional.

### Fixed
- **The plugin's MCP server is declared in `.claude-plugin/plugin.json`** instead of a root `.mcp.json`. Opening Claude Code inside a clone of this repository no longer shows a failing `markdownattractor` server (the root file was read as a project server, where `${CLAUDE_PLUGIN_ROOT}` is unset). The plugin manifest also names its icon (`logo/mda_logo.jpg`). The plugin and marketplace descriptions no longer say "no API key": the default backend uses your own Anthropic API key, or a free local model. Verified with a marketplace install from a local checkout under an isolated config: the plugin's server connects.
- **Dependencies:** `rmcp` 3.9.0 and `rusqlite` 0.41 (bundled SQLite 3.54.1) clear RUSTSEC-2026-0457, -0459, -0461 and -0462 (Codex review `docs/reviews/codex/2026-11-10-deps-advisories.md`).

## [0.1.1] — 2026-09-22

### Fixed
- The plugin failed to load when installed from the marketplace: `plugin.json` pointed at `hooks/hooks.json`, `skills/` and `.mcp.json`, which Claude Code loads automatically from their standard locations and then rejected as duplicates ("Duplicate hooks file detected"). The three keys are gone; a `--plugin-dir` load had masked it.

## [0.1.0] — 2026-09-22

First tagged release: five prebuilt archives and `SHA256SUMS` on GitHub Releases, fetched by the SessionStart hook.

### Added
- **Release pipeline (ADR-0005).** `.github/workflows/release.yml` builds `mda-{darwin,linux,windows}-{arm64,x64}.tar.gz` and `SHA256SUMS` on every `v*` tag (dry run through `workflow_dispatch`), installs the linux-x64 archive through the real `scripts/bootstrap.sh` as its gate, signs and notarises macOS binaries when the Apple secrets exist, and publishes a GitHub Release. Intel macOS gets a lexical-only build. `scripts/dev/check-version.sh` (also in CI) keeps `VERSION`, `plugin.json`, `marketplace.json` and `Cargo.toml` in step; `scripts/dev/bump-version.sh` changes them together. `docs/design/distribution.md`.
- **First-run experience (plan §9.5).** `mda start` on a fresh root waits for the first cards (bounded, 60 s) and prints one real example query with its hit and line range; `--no-example` skips it and the SessionStart hook passes it. `mda cost [--since]` reads the usage ledger per day and per model/outcome and says that tokens saved on reads are not measured yet. `mda diagnostics [--out]` writes a redacted bundle (home directory, workspace id and hot paths redacted; no document content) for issue reports. `mda nudge on|off [--global]` switches the search-first reminder per root (`config.toml`) or everywhere (`${CLAUDE_PLUGIN_DATA}/nudge.off` through `MDA_NUDGE_FILE`); the hook honours both.
- `mda index <directory>` treats the directory as the root instead of failing with "is a directory".
- The plugin's MCP server was watched loading in a real Claude Code session (`claude -p --plugin-dir`): tools appear as `mcp__plugin_markdownattractor_markdownattractor__mda_*` and answer; recorded in `docs/design/mcp.md`.
- **Search layer (ADR-0004).** Card embeddings with a local `bge-small-en-v1.5` model (fastembed, static ONNX Runtime, downloaded once, never inside a query) as a third fused list; `mda explain` shows cards, raw and vector lists; `mda embeddings local-small|off`, `mda rebuild --embeddings`. Golden set: hybrid success@5 0.983 vs 0.883 lexical.
- **MCP server.** `mda mcp` (stdio, rmcp 3) with `mda_search`, `mda_card`, `mda_open`, `mda_timeline`, `mda_recent`, `mda_stale`, `mda_status`; declared by the plugin in `.mcp.json`.
- `mda timeline`, `mda recent`, `mda stale`, `mda eval --golden` (success@k, MRR@k, `--record`); `evals/golden` with 32 documents and 60 queries; `docs/benchmarks.md`.
- **Daemon (ADR-0003).** `mda start` watches a folder and keeps its index live: `notify` watcher, debounced intake with a size-stable check, rename detection by content hash (history kept, zero model calls), ignore-rule reconciliation, hot-path-first bounded summarization rounds with exponential backoff, and a newline-JSON control socket. `mda stop|restart|watch|pause|resume`; `status` and `doctor` show the live daemon; `mda index` delegates to a running daemon; the SessionStart hook restarts the daemon for previously indexed projects. Measured on this repo's docs: raw-searchable 1.3 s after save, card 4.6 s after save.
- Codex review of the daemon step (16 findings, all addressed): symlink-safe state files, OS file lock for one-daemon-per-root, `BEGIN IMMEDIATE` store transactions, environment failures defer instead of failing sections, bounded IPC.

### Changed
- MSRV is 1.89 (`File::try_lock`).
- **Backends (ADR-0002).** The Claude Messages API with your own key is the default; an OpenAI-compatible local server (llama.cpp + gpt-oss-20b documented) is the second option; spawning `claude -p` is opt-in only and requires acknowledging Anthropic's third-party login policy. `mda backend`, per-backend `mda doctor` checks, `docs/guides/local-model.md`.

### Added
- `mda index | search | open | card | status`: parse markdown into heading-delimited sections with exact line ranges, make them raw-searchable immediately (FTS5), summarize new sections through the user's own `claude -p` (Haiku, thinking off, structured output, Sonnet escalation), validate every card with evidence grounding, and search with reciprocal rank fusion over cards and raw text plus a recency prior and `--since/--until/--in` filters.
- Read-time staleness check: `mda open` re-hashes the section and returns the current lines with `stale: true` if the file changed after indexing.
- Deterministic cards for heading-only sections; `--retry-failed`, `--limit`, and daily token budget enforcement for large corpora.
- Plugin skeleton: manifest, repo-as-marketplace catalog, `/mda` and `search-first` skills, bootstrap hook, default-on nudge.
- Cargo workspace (`mda-core`, `mda-cli`), CI (fmt, clippy, tests on three OSes, MSRV, coverage gate, cargo-deny, rustdoc, shellcheck), weekly security audit, Dependabot.
- Development workflow hooks and skills under `.claude/` and `scripts/dev/`.
- Project plan, Codex pre-mortem review, charter.
