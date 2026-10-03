# S3 — connection attribution spike

Throwaway feasibility code. Answers one question: can every outbound connection be
attributed to the right program, including short-lived processes, containers and
namespaces? See `RESULT.md`.

- `s3-ebpf/` — exec/fork/exit tracepoints, `cgroup_mkdir`, and the `tcp_connect` kprobe
  that joins against the exec cache in the kernel
- `s3-common/` — shared records plus the tracepoint offsets passed in from userspace
- `s3/` — loader: reads the offsets from `/sys/kernel/tracing`, primes the cache from
  `/proc`, drives the five workloads and judges attribution
- `logs/` — raw runs with and without priming

Never merged into product code.
