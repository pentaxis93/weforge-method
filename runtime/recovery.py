"""The single persisted reconciliation of an unsuccessful attempt.

Pure derivations over committed journal entries, plus the fixed, method-independent
reconciliation template. The live supervisor and the cold path (recover, start,
resume, inspect) apply the same rules to the same records:

- An attempt without a usable result (a failed receipt, or none recorded yet)
  leaves its run unresolved: no fresh advance follows it.
- A failed advance gets at most one reconciliation: a fresh `reconcile` invocation
  whose reservation names it (`reconciles`). That reservation is the durable
  recovery-used flag. It is committed under the run's control lock, after the stop
  check and before the gate is released, so it precedes any launch and survives
  restarts; a failed or interrupted spawn still consumes it.
- A reconciliation without a usable result is never reconciled again: the run
  stops unresolved (`spent`). One that returns a valid result applies its
  disposition, so another advance may follow within limits.
- Only a later independently successful advance restores the single
  reconciliation for a later failure.
- Stop and exhausted limits outrank recovery; callers check them first.
- An explicit new run carries the prior run's unresolved attempt (a `carry`
  journal entry committed before the new run becomes current) into a
  reconciliation-only first attempt under the new run's finite allowance.
"""
from __future__ import annotations

from dataclasses import dataclass
from typing import Mapping, Sequence

# The fixed reconciliation template. It replaces only the assignment of a
# reconcile invocation: entry, context, authority, execution and limits stay the
# request's, the original exclusions are carried first and the unit is kept.
RECONCILE_WORK = (
    "Reconcile the unsuccessful previous attempt named in this invocation's prior field; do "
    "not perform its assignment. Inspect that previous invocation (invocation.json in the prior "
    "invocation directory records its original assignment), its output logs (stdout.log, "
    "stderr.log), observation.json and any result.json, its receipt, the last returned "
    "checkpoint and the evidence of every effect it may have had on the owning record, the "
    "checkout and external targets. Repair or record the observed state through the method, "
    "with a complete checkpoint readback. The method decides whether another advance is safe.")
RECONCILE_RETURN = (
    "The observed state of the previous attempt is recorded through the method and exactly one "
    "disposition is returned: continue only when the method establishes that another advance is "
    "safe; blocked, naming the observation needed, when an effect has no observable receipt or "
    "readback; await-decision when a decision is required; fulfilled only when the endpoint is "
    "already established")
RECONCILE_EXCLUSIONS = (
    "Do not retry the original assignment",
    "Perform no new development or publication",
    "Never assume that an effect without an observable receipt or readback failed and never "
    "repeat it; return blocked with the observation needed",
    "Do not expand the endpoint or scope beyond the supplied authority")


@dataclass(frozen=True)
class Unresolved:
    """The attempt a run must reconcile, or stop unresolved on."""
    run_id: str
    invocation_id: str
    kind: str
    receipt: int | None  # journal sequence of its receipt in its own run; None if unrecorded
    spent: bool  # the run's single reconciliation is already used
    carried: bool  # carried from an earlier run by this run's `carry` entry

    def to_json(self) -> dict:
        return {"run_id": self.run_id, "invocation_id": self.invocation_id, "kind": self.kind,
                "receipt": self.receipt, "spent": self.spent, "carried": self.carried}


def reconcile_assignment(original: Mapping, carried: Mapping | None = None) -> dict:
    """The reconcile invocation's assignment: the template plus the original bounds.

    `original` is the assignment of the run that launches the reconciliation. When the
    attempt was carried from an earlier run (`carried` is that run's assignment), both
    runs bound this work, so the template carries the union of their exclusions: the new
    request's first, then any the carried run added. The unit stays the launching run's.
    """
    exclusions = list(original.get("exclusions", ()))
    for exclusion in (carried or {}).get("exclusions", ()):
        if exclusion not in exclusions:
            exclusions.append(exclusion)
    assignment = {"work": RECONCILE_WORK, "return_condition": RECONCILE_RETURN,
                  "exclusions": [*exclusions, *RECONCILE_EXCLUSIONS]}
    if "unit" in original:
        assignment["unit"] = original["unit"]
    return assignment


def recovery_used(entries: Sequence[Mapping]) -> bool:
    """Whether a reconciliation was reserved since the last independently successful advance."""
    used = False
    for entry in entries:
        if entry["type"] == "reservation" and entry["kind"] == "reconcile":
            used = True
        elif (entry["type"] == "receipt" and entry["kind"] == "advance"
              and entry["outcome"] == "returned"):
            used = False
    return used


def unresolved_attempt(run_id: str, entries: Sequence[Mapping]) -> Unresolved | None:
    """The run's last attempt when it has no usable result, or its carried attempt."""
    reservations = [entry for entry in entries if entry["type"] == "reservation"]
    if not reservations:
        carry = next((entry for entry in entries if entry["type"] == "carry"), None)
        if carry is None:
            return None
        return Unresolved(carry["run_id"], carry["invocation_id"], carry["kind"], carry["receipt"],
                          spent=False, carried=True)
    last = reservations[-1]
    receipt = next((entry for entry in entries if entry["type"] == "receipt"
                    and entry["invocation_id"] == last["invocation_id"]), None)
    if receipt is not None and receipt["outcome"] == "returned":
        return None
    return Unresolved(run_id, last["invocation_id"], last["kind"],
                      receipt["seq"] if receipt is not None else None,
                      spent=recovery_used(entries), carried=False)


def carry_entry(pending: Unresolved) -> dict:
    """The journal entry through which a new run carries `pending` (it has a receipt)."""
    if pending.receipt is None:
        raise ValueError(f"attempt {pending.invocation_id} has no recorded receipt to carry")
    return {"type": "carry", "run_id": pending.run_id, "invocation_id": pending.invocation_id,
            "kind": pending.kind, "receipt": pending.receipt}
