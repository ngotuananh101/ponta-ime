# PontaIME - Claude Code implementation handoff

This archive contains the complete engineering specification and a ready-to-use Claude Code project configuration, not the implemented Rust application. It is intended for a new repository or a carefully merged handoff into an existing repository.

## Quick start (Linux)

```bash
mkdir -p ponta-ime
unzip -n PontaIME_Claude_Code_Handoff.zip -d ponta-ime
cd ponta-ime
ls -la
# Initialize only if this is a new standalone repository.
git init
claude
```

Run the commands from the directory where the ZIP was downloaded; otherwise use its actual path. Do not run git init inside an existing repository or nested project. For an existing repo, inspect conflicts and merge instruction/configuration files manually; `unzip -n` will not overwrite them. Copy hidden `.claude/` as well as visible Markdown files. Never upload secrets or personal typing logs.

Inside Claude Code:
1. Use `/agents` to check the seven project agents and `/context` to inspect loaded instructions. Use normal permission prompts.
2. Send: `Read START_PROMPT.txt and execute it. Implement Task 01 (M0 + M1), run actual checks, and stop at the gate.`
3. Review the resulting changes and docs/STATUS.md. Commit only reviewed files when ready.
4. For the next milestone, send: `Read docs/STATUS.md and CLAUDE_TASKS.md. Verify the previous gate, then implement Task 02 only, following CLAUDE.md.` Repeat with the relevant task number. Task 09 is optional and requires a platform decision.

If Claude Code is not installed, follow the official setup documentation at https://code.claude.com/docs/en/overview. No account, credential, model selection, permission bypass, plugin, hook, or system package installation is included in this handoff. Agent model selection is inherited. Permission settings are project defaults, not an OS sandbox; user/managed configuration and Claude version may affect behavior. Do not grant blanket permissions on your desktop.

## Contents
- `PontaIME_IMPLEMENTATION_SPEC.md`: engineering specification, requirements, example APIs, golden fixtures, runtime delivery contract, quality gates, sources and M0-M9 roadmap.
- `AGENTS.md`: shared repository rules for coding agents.
- `CLAUDE.md`: import of shared rules plus lead workflow, delegation matrix, review and resume protocol.
- `CLAUDE_TASKS.md`: implementation prompts for M0-M9 and independent review.
- `START_PROMPT.txt`: ready-to-send first task.
- `.claude/settings.json`: normal permission mode; bypass mode disabled in project settings.
- `.claude/agents/`: seven specialist definitions (architecture, Rust core, Vietnamese rules, runtime, Linux integration, QA and review).

## Local versus headless development
M0-M5 can run with Rust and synthetic tests without a graphical session. M6-M8 need separate native build and real desktop verification for supported configurations. Do not call a headless mock result a Wayland/X11 PASS. Never auto-install or switch the system IME. Keep a known-good input method available during manual testing.

## Important decisions and limits
The engineering requirements are carried over from the earlier handoff: independent pure-Rust core, no AI features, no prediction, no telemetry, offline runtime, preedit default, non-preedit opt-in until verified. MIT remains a proposal, not a granted license or a decision to replace existing license. This ZIP contains no compiled binary or tested implementation. The configuration was checked for JSON/YAML syntax and archive integrity; loading it in a live Claude Code session has not been tested in the packaging environment.

Claude Code references:
- Project instructions: https://code.claude.com/docs/en/memory
- Subagents: https://code.claude.com/docs/en/sub-agents
- Settings: https://code.claude.com/docs/en/settings
- Permissions: https://code.claude.com/docs/en/permissions
