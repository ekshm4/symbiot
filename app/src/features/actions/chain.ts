// The audit log's integrity chain: `AuditLog::verify_chain` from
// `agent-internal-interfaces.md`, as the App understands it.
//
// WHY this lives in the App at all, when the real verification runs on the
// Agent: `audit-viewer` behaviour 3 shows "✓ or the first broken record", and
// a view that can only display whatever `audit.verify` hands it cannot be
// tested against a tampered log without a verifier that actually detects
// tampering. Putting the chain rules here gives the section's fakes a real
// one, so `verify_chain` can be driven with a record whose content was
// altered and assert the view names THAT record.
//
// The consequence of getting it wrong is the whole point of the audit log: a
// verifier that cannot distinguish an altered record from an intact one turns
// every ✓ into a false assurance, and the log stops being evidence. So the
// chain is computed over the record's full content, not over its id, and a
// record is checked twice — once against its own hash and once against its
// predecessor's — because tampering can either rewrite a record or splice the
// sequence, and only the back-link catches the splice.

import type { AuditRecord, ChainStatus } from "./types";

/** The hash of the record before the first one. */
export const GENESIS_HASH = "0".repeat(64);

/**
 * The bytes a record's hash covers: everything except the hash itself.
 *
 * `prev_hash` IS covered. If it were not, an attacker could re-point a record
 * at a different predecessor and the content hash would still match, which is
 * precisely the splice this function exists to make detectable.
 */
function contentOf(rec: AuditRecord): string {
  return JSON.stringify([
    rec.id, rec.at, rec.actor.type, rec.actor.id, rec.actor.display,
    rec.actor.model ?? null, rec.kind, rec.subject, rec.input, rec.outcome,
    rec.detail, rec.prev_hash,
  ]);
}

/**
 * A 256-bit hash of a record, as 64 hex characters.
 *
 * This is NOT SHA-256, and must never be mistaken for it: the Agent computes
 * the real one (`[u8; 32]`, `agent-internal-interfaces.md`) and the App only
 * ever re-checks what it was handed. This is a deterministic,
 * dependency-free, avalanching fold used so the section's fakes can seal and
 * break a chain in a test. It is collision-resistant enough for nothing at
 * all, which is why no production path calls it — only `fakeActionsAgent`
 * does. Shipping this as the real chain would be a security bug.
 */
export function hashRecord(rec: AuditRecord): string {
  const text = contentOf(rec);
  // Eight independent FNV-1a lanes, each seeded differently and each stepped
  // over the whole string, concatenated to 64 hex characters. One lane would
  // give 32 bits, which a test could collide by accident.
  const out: string[] = [];
  for (let lane = 0; lane < 8; lane += 1) {
    let h = (0x811c9dc5 ^ (lane * 0x9e3779b9)) >>> 0;
    for (let i = 0; i < text.length; i += 1) {
      h = (h ^ text.charCodeAt(i)) >>> 0;
      // FNV prime 16777619, as shifts, to stay inside 32-bit integer maths.
      h = (h + (h << 1) + (h << 4) + (h << 7) + (h << 8) + (h << 24)) >>> 0;
    }
    out.push(h.toString(16).padStart(8, "0"));
  }
  return out.join("");
}

/**
 * Link records into a chain, oldest first, filling `prev_hash` and `hash`.
 *
 * Returns new records; the inputs are not mutated, so a test can keep an
 * untampered copy to compare against.
 */
export function sealChain(
  records: readonly AuditRecord[], genesis = GENESIS_HASH,
): AuditRecord[] {
  const out: AuditRecord[] = [];
  let prev = genesis;
  for (const rec of records) {
    const linked: AuditRecord = { ...rec, prev_hash: prev, hash: "" };
    linked.hash = hashRecord(linked);
    out.push(linked);
    prev = linked.hash;
  }
  return out;
}

/**
 * Verify a sealed chain, oldest first.
 *
 * Reports the FIRST record that fails, which is what behaviour 3 shows, and
 * says which half failed: `content` when the record's stored hash no longer
 * matches its own fields, `link` when its `prev_hash` does not match the
 * record before it. Both are reported because they mean different things to
 * the reader — one record was rewritten, versus one or more records were
 * removed or reordered.
 *
 * `checked` is returned on success as well as failure. A caller that only
 * looked at `ok` could not tell a verified log from an empty one, and
 * `audit-viewer` must not show a ✓ over zero records.
 */
export function verifyChain(
  records: readonly AuditRecord[], genesis = GENESIS_HASH,
): ChainStatus {
  let prev = genesis;
  let checked = 0;
  for (const rec of records) {
    checked += 1;
    if (rec.prev_hash !== prev) {
      return { ok: false, checked, broken_id: rec.id, reason: "link" };
    }
    if (hashRecord(rec) !== rec.hash) {
      return { ok: false, checked, broken_id: rec.id, reason: "content" };
    }
    prev = rec.hash;
  }
  return { ok: true, checked };
}
