# Proactive execution and overnight work

The scheduler is a native OS service, not an LLM loop running continuously at full speed. It operates on user goals, registered triggers, durable tasks and deterministic resource/authorization gates. Works without cloud AI; network tools are optional scoped capabilities and cannot silently transmit private data. The model is invoked only when useful.

## Trigger and execution protocol

Events: explicit request, approved goal with pending next step, deadline, workspace change, scheduled idle/overnight window. No inferred sleep from sensors by default; use user-selected quiet hours, charging/idle state and explicit background policy. Trigger deduplication, deadline, cooldown and bounded retry prevent loops.

Plan record: goal ID, source, objective, acceptance tests, dependency graph, allowed workspace, requested capabilities, estimated CPU/GPU/NPU time, RAM/storage/network/energy budgets, deadline, retry policy, checkpoint and impact class. Use deterministic admission. Work is partitioned into small cancellable steps. State: proposed → admitted → queued → running → verify → staged/completed, or paused/blocked/failed/cancelled. Journal before side effects, idempotency keys and reconciliation after reboot. Limit cycles, steps and tokens. Save results incrementally. Stop on exhausted budget, revoked permissions, thermal pressure, user foreground activity, uncertainty requiring input or no progress.

## Standing authorization

The user may grant bounded recurring permission for local read, study drafts, sandboxed project modifications, build/test and permitted research; select folders, duration, cost, network and maximum impact. The AI does not repeatedly ask for already authorized low-impact steps. Scope must be checked again before each effect, not only at planning. New recipients, external publication, spending, credential changes, irreversible deletion and other high-impact operations require explicit authorization for the action or narrowly scoped policy where appropriate; never bypass system security. Work in draft branches/snapshots; preserve originals. Never execute untrusted commands just because a document suggests them. No unattended privileged OS updates.

## Overnight resource scheduling

User chooses on/off, quiet hours, charging-only or battery floor, completion deadline, network, energy budget and allowed projects. Default favor charging with adequate thermal headroom. If locked storage is inaccessible, pause work needing it rather than weakening encryption. If unplugged, overheated, low battery, incoming call or interactive demand, checkpoint and yield. Allow wakeups only by configured policy; avoid waking screen or disturbing sleep. Hardware governors retain hard limits. Deep sleep remains possible when no useful task can run.

## Morning handoff

Per goal: actual artifacts and links, diffs/test output, status completed/partial/blocked, evidence, time and resource use, next steps, decision needed. Summarize prioritised results; user can review/apply/revert, continue, pause or discard. No fabricated completion or duplicate work; if time ran out, expose remaining dependency and checkpoint.

## Scenarios

- Exam: with authorized syllabus/notes, identify gaps, create study roadmap, practice problems, explained solutions and self-check quiz. Validate exercises; no cheating on active exams.
- Game development: expand idea into design pillars, scope, architecture, asset list, playable prototype or incremental patches if tools/budget allow. Run actual tests; a roadmap is not a shipped AAA game.
- Unfinished project: inspect scoped workspace, diagnose blockers, propose patch, run tests, preserve changes in isolated workspace, provide reviewable diff and honest status.
- New idea: collect permitted evidence, compare alternatives, produce hypotheses and practical next experiments; distinguish original user ideas from AI suggestions.

Acceptance: simulated clock/idle/charging events, denied/revoked permission, interrupted task/reboot, duplicate trigger, resource exhaustion, foreground preemption, overnight partial result, no work/no wakeup, and morning artifact integrity. Then repeat with real model/device; fixtures are not proof of autonomy.
