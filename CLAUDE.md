@AGENTS.md

# Claude Code - PontaIME lead session

## Sources of truth
- Read `PontaIME_IMPLEMENTATION_SPEC.md` in full before implementation. Read `CLAUDE_TASKS.md` for the assigned milestone and `docs/STATUS.md`, `docs/DECISIONS.md` when they exist. Follow existing nested project instructions.
- The product is a new deterministic, offline Vietnamese IME in Rust. No AI, prediction, tone guessing, telemetry, keystroke capture or existing Vietnamese IME core. Claude is a development tool only.
- Treat examples in the specification as proposed contracts until M0 records their exact semantics. Never claim untested safety or speed. Preedit is default; non-preedit stays opt-in and must not erase unverified text.

## Startup and scope
1. Inspect git status, existing code/license and toolchain. Preserve all user changes. Do not create a new repository if one exists. Read the current milestone and prior gate evidence. If no implementation exists, start M0 + M1 only.
2. Make a short execution plan, then implement and run real tests. Do not merely produce a plan. Document uncertainties in `docs/DECISIONS.md`; use conservative text-preserving behavior. Ask for approval only when a scope, privilege, licensing or system-level change needs it.
3. Delegate according to the table below. The lead session remains responsible for integration, final tests, acceptance and truthful reporting. Subagents are optional; use sequential execution if unavailable or work cannot be safely partitioned.

## Delegation matrix
| Milestone | Primary specialist | Independent/supporting specialist |
|---|---|---|
| M0 foundation | ponta-architect | ponta-qa |
| M1 Unicode | ponta-rust-core | ponta-qa, ponta-reviewer |
| M2 orthography | ponta-vietnamese-rules | ponta-rust-core, ponta-qa |
| M3 input methods | ponta-rust-core | ponta-vietnamese-rules, ponta-qa |
| M4 stabilization | ponta-qa | ponta-reviewer, ponta-rust-core |
| M5 runtime | ponta-runtime | ponta-qa, ponta-reviewer |
| M6 IBus | ponta-linux-integration | ponta-runtime, ponta-reviewer |
| M7 compatibility | ponta-linux-integration | ponta-qa |
| M8 settings/packaging | lead session | ponta-linux-integration, ponta-qa, ponta-reviewer |
| M9 expansion (approval required) | ponta-architect | target-platform specialists |

## Coordination and ownership
- Each delegation states milestone, objective, input contract, exact writable files/directories, forbidden files, tests and expected report. No recursive delegation needed.
- Never let parallel agents modify the same paths. The lead owns root manifests, Cargo.lock, toolchain, public shared contracts, CI and docs/STATUS.md. Subagents propose changes to these files instead of editing them unless the lead explicitly assigns sole ownership. Use isolated worktrees only when available and with a merge plan; sequential shared-checkout changes are the default.
- Reviewers inspect without modifying code. Do not change fixtures merely to make failures green. Fix the cause and retain regressions.
- After each milestone run AGENTS.md quality gates, plus relevant targeted tests. The lead records commands, exit codes, test counts, benchmark details and NOT RUN/NOT TESTED evidence, then runs independent review and fixes blocking findings.
- Stop at the requested gate. Do not automatically advance milestones, commit, push, install the IME, modify desktop defaults or use sudo. Never use permission bypass. If the user wants to install dependencies or test on a desktop, describe the exact commands and impact for approval first.
- Do not collect real input, surrounding text or credentials in agent transcripts, logs or test fixtures. No secret access is needed. Do not paste real typing logs into Claude.

## Resume protocol
Open a new session or resume with the current repository. Read STATUS and DECISIONS, verify previous gate evidence against the actual branch, and run the next explicitly requested task from CLAUDE_TASKS.md. Update status even if blocked; report which test or platform is not verified. Never equate mocked or headless checks with real desktop compatibility.
