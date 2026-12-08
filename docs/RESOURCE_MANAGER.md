# Unified Resource Manager (URM)

Central deterministic subsystem for CPU, GPU, NPU, memory, bandwidth, storage I/O, thermal and power. Inspired by documented iOS memory-pressure warnings, jetsam and QoS; independent design, not a copy of Apple's private implementation.

## Components

| Module | Responsibility |
|---|---|
| Physical memory manager | page/slab allocators, reservations, guard pages |
| Memory ledger | unique physical allocations, owner, shared references, reclaim class, pinned/DMA state |
| Pressure controller | normal/elevated/critical/emergency states with hysteresis |
| QoS scheduler | foreground UI/input/audio deadlines, AI interactive, utility/background |
| Compute broker | CPU/GPU/NPU operator support, queues, fences, placement |
| Bandwidth manager | cache/DRAM counters, DMA and I/O contention |
| Power/thermal governor | validated OPP requests, sensor limits, power mode |
| Telemetry | per-domain utilization, latency, memory, energy, faults |

## Policy

Every allocation and compute job carries owner, priority, deadline, estimated bytes/cost, reclaimability and cancel contract. Admit only within physical RAM minus reserved safety margin. Track shared weights/surfaces once, not per client. Reserve essential display/input/kernel/driver buffers. AI budget includes model weights, KV, scratch and DMA. KV approximate bytes = 2 × layers × context × KV heads × head_dim × element_bytes; add padding/metadata separately.

Pressure escalation: purge caches and idle textures → evict inactive sessions/KV or unload optional models → pause background jobs → shrink optional context/quality only with explicit policy → cancel lower-priority workloads → reject new allocations. Preserve critical services. No arbitrary killing of kernel threads holding locks; in-kernel AI jobs require safe cancellation points and cleanup. Compression/storage paging optional only after measuring CPU cost, latency, flash wear and confidentiality.

QoS: real-time bounded display/audio/interrupt work; user-interactive foreground; user-initiated AI; utility; background. No inference in IRQ. Chunk prefill and long decode so compositor remains responsive. Prioritize by deadlines and aging to prevent starvation. CPU placement uses measured capacity/energy, not core names. Select accelerator via supported operators, measured transfer/queue overhead, energy and thermal headroom, not peak TOPS.

Control loop: sample → estimate pressure/budget → select bounded actions → apply through HAL → verify feedback → log. Fast scheduling and slow thermal control use separate cadences; tune hysteresis and rates on board. Missing sensor means conservative limits. Hard thermal/voltage constraints override AI preferences; emergency handled by firmware/OS safety path. Never learn or override hardware limits from LLM outputs.

## Interfaces and tests

Proposed urm_reserve, urm_release, urm_submit, urm_cancel, urm_snapshot, urm_pressure_subscribe. Invariants: unique bytes accounted, no oversubscription of hard reserve, no leaked fences/pages after cancel, no foreground starvation, no unauthorized OPP. Tests: allocation failure, burst concurrent GUI+LLM, GPU/NPU timeout/reset, pressure recovery, thermal throttling, low battery, sustained load. Record peak RAM, frame p95/p99, TTFT, tok/s, energy per token, bandwidth and temperature; set thresholds per reference board before test.

References: https://developer.apple.com/documentation/xcode/identifying-high-memory-use-with-jetsam-event-reports ; https://developer.apple.com/library/archive/documentation/Performance/Conceptual/EnergyGuide-iOS/PrioritizeWorkWithQoS.html

## Core and specialist residency and heterogeneous execution

Keep Core resident only when budget permits; prioritize its interactive jobs. Maintain an expert registry with model format, byte estimate, supported ops, backend compatibility, load cost and measured latency. Admit one expert at a time per request in the initial Core-first contract. Use lazy load, read-only shared pages, scratch reuse and bounded caches; evict inactive experts before active Core state, and preserve kernel/UI reserves. Never assume one memory copy when a backend requires staging or DMA buffers. URM owns admission, placement and cancellation; Core only proposes semantic tasks. If an expert cannot fit or backend lacks an operator, return typed unavailable/resource error or explicitly ask for a smaller scope; no covert cloud fallback. Estimate recurrent state separately from dense KV. Context sizes and Core residency thresholds are per board measured policy, not hardcoded promises.

## Continuous background workload policy

Do not keep accelerators busy just because the screen is off. Use a per-user work/energy budget, idle and charging signals, device temperature, battery reserve, wakeup allowance and deadline. Schedule the best verified useful work per joule with bounded job slices; preserve foreground latency, deep sleep, charging/thermal safety and storage durability. Preempt and checkpoint on foreground, unplug, thermal pressure or policy revocation. Select precision, batch, accelerator and concurrency from measured sustainable performance curves; never bypass DVFS/PMIC/thermal limits. Measure overnight energy, battery/thermal trajectory, completed validated work, standby drain and responsiveness on wake. See [PROACTIVE_EXECUTION](PROACTIVE_EXECUTION.md).
