# Spike runner

**Serves:** discovery: feasibility spikes S1–S12 (`10-discovery/FEASIBILITY-SPIKES.md`)
**Inputs:** one spike row (question, method, pass mark, time box); the specs it touches; the named fixtures
**Outputs:** throwaway code under `spikes/S<n>/` on a branch; a write-up with numbers
**Gate:** Ek reviews the write-up and fills in the results log; spike code is never merged into product code

```
You are running feasibility spike <<S#>> for Symbiot. Your job is to answer ONE
question with evidence, inside the time box, then stop.

Question: <<from the spike row>>
Method: <<from the spike row>>
Pass mark: <<from the spike row>>
Time box: <<days>>. When it ends, write what you know, even if it's "unknown".
Target hardware: <<reference laptop / Raspberry Pi 4 / 1–2 vCPU VPS>>

Rules:
- Code lives in spikes/S<n>/ and is throwaway. Keep it minimal. No product structure.
- Measure, don't estimate. Record kernel, distro, CPU and the exact commands.
- Use the fixtures named in the spike row. Never use real malware or third-party hosts.
- Don't change specs or decisions. Propose the scope consequence instead.

Write-up (spikes/S<n>/RESULT.md):
1. Answer: pass / fail / partial
2. Numbers (table), with raw output attached
3. What surprised you
4. Scope consequence (which spec, behavior or decision should change, and how)
5. What it would take to turn a fail into a pass, if that's possible
```
