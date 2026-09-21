"""Version 2 supplied-stage contracts over the existing supervised process machinery.

The caller selects practices and recovery. This module never chooses or repeats work.
"""
from __future__ import annotations

import hashlib
from pathlib import Path
import uuid

from . import protocol as p, state, ownership

MIGRATION = ("Version-1 execution is retired. Inspect and explicitly stop the old run, "
             "reconcile its ownership and uncertain effects, then start a version-2 request; "
             "preserve its historical records.")
NEW_ROUTE_FIELDS = ("schema_version", "tier", "effort", "reason", "config_sha256")
LEGACY_ROUTE_FIELDS = ("category", "reason", "config_sha256")
NEW_EVIDENCE_FIELDS = ("schema_version", "tier", "classification_reason", "harness", "model",
                       "effort", "permissions", "permissions_evidence", "restrictions",
                       "tier_assignment", "harness_permissions", "config_path", "config_sha256",
                       "config_schema_version")
LEGACY_EVIDENCE_FIELDS = ("category", "classification_reason", "backend", "model", "effort",
                          "permissions", "permissions_evidence", "restrictions",
                          "category_assignment", "backend_permissions", "config_path",
                          "config_sha256", "config_schema_version")


def validate_stage(obj, *, fresh=False):
    from . import dispatch
    p.require_fields(obj, "stage", ("entry", "assignment", "context", "route", "basis"),
                     ("restrictions", "practice"))
    supplied_route = obj["route"]
    if not isinstance(supplied_route, dict):
        p.fail("stage.route must be an object")
    if supplied_route.get("schema_version") == 4 or fresh:
        route = dispatch.stage_selection(obj.get("practice"), supplied_route)
    elif "practice" in obj:
        p.fail("historical stage routes cannot carry practice; fresh stages require route schema 4")
    elif "schema_version" in supplied_route:
        route = p.require_fields(supplied_route, "stage.route", NEW_ROUTE_FIELDS)
        if type(route["schema_version"]) is not int or route["schema_version"] not in (2, 3):
            p.fail("stage.route.schema_version must be the integer 2 or 3")
        for key in ("tier", "effort", "reason"):
            p.require_text(route[key], f"stage.route.{key}")
        tiers = (("specified", "established", "open", "foundational")
                 if route["schema_version"] == 2
                 else ("mechanical", "focused", "general", "advanced"))
        if route["tier"] not in tiers:
            p.fail("stage.route.tier is not supported for its schema version")
        if route["effort"] not in ("low", "medium", "high", "xhigh"):
            p.fail("stage.route.effort is not a supported effort")
    else:
        route = p.require_fields(supplied_route, "stage.route", LEGACY_ROUTE_FIELDS)
        for key in ("category", "reason"):
            p.require_text(route[key], f"stage.route.{key}")
    p._pattern(route["config_sha256"], "stage.route.config_sha256", p.SHA256, "a SHA-256 digest")
    basis = p.require_fields(obj["basis"], "stage.basis",
                             ("record_sha256", "run_id", "receipt", "checkpoint"))
    p._pattern(basis["record_sha256"], "stage.basis.record_sha256", p.SHA256, "a SHA-256 digest")
    if basis["run_id"] is not None:
        p.validate_run_id(basis["run_id"])
    if basis["receipt"] is not None:
        p._count(basis["receipt"], "stage.basis.receipt")
    if basis["checkpoint"] is not None:
        p._pattern(basis["checkpoint"], "stage.basis.checkpoint", p.CHECKPOINT_ID, "a checkpoint ID")
    restrictions = obj.get("restrictions", {})
    if not isinstance(restrictions, dict) or set(restrictions) - set(p.BACKENDS):
        p.fail("stage.restrictions must be keyed by supported backend")
    if any(not isinstance(settings, dict) for settings in restrictions.values()):
        p.fail("stage.restrictions backend settings must be objects")
    return {**({"practice": obj["practice"]} if "practice" in obj else {}),
            "entry": p._entry(obj["entry"], "stage.entry"),
            "assignment": p._assignment(obj["assignment"], "stage.assignment"),
            "context": p._context(obj["context"], "stage.context"),
            "route": dict(route), "basis": dict(basis), "restrictions": restrictions}


def validate_stored_request(obj):
    p.require_fields(obj, "stored v2 request", ("schema_version", "workspace", "body", "record",
                     "unit", "authority", "stage", "entry", "assignment", "context", "execution",
                     "route", "routing_snapshot"), ("migration", "execution_restrictions"))
    if type(obj["schema_version"]) is not int or obj["schema_version"] != 2:
        p.fail("request.schema_version must be 2")
    p._absolute_path(obj["workspace"], "workspace")
    p.validate_body(obj["body"])
    p.require_path(obj["record"], "record")
    p._token(obj["unit"], "unit")
    p._authority(obj["authority"], "authority")
    validate_stage(obj["stage"])
    p._entry(obj["entry"], "stored entry")
    p._assignment(obj["assignment"], "stored assignment")
    p._context(obj["context"], "stored context")
    if obj["assignment"].get("unit") != obj["unit"] or obj["stage"]["assignment"].get("unit") != obj["unit"]:
        p.fail("stored stage unit does not match the run contract")
    p.validate_execution(obj["execution"])
    validate_route_evidence(obj)
    return obj


def validate_route_evidence(obj):
    """Re-read retained route bytes without consulting mutable operator configuration."""
    from . import dispatch
    route = obj["route"]
    if not isinstance(route, dict):
        p.fail("retained route must be an object")
    route_version = route.get("schema_version")
    tier_route = "schema_version" in route
    fields = NEW_EVIDENCE_FIELDS if tier_route else LEGACY_EVIDENCE_FIELDS
    if tier_route and (type(route_version) is not int or route_version not in (2, 3, 4)):
        p.fail("retained route.schema_version must be the integer 2, 3 or 4")
    if route_version == 4:
        fields = (*NEW_EVIDENCE_FIELDS, "practice")
        if obj["stage"].get("practice") in dispatch.COORDINATOR_PRACTICES:
            fields = tuple(f for f in fields if f not in ("tier", "tier_assignment")) + (
                "assignment", "coordinator_assignment")
    p.require_fields(route, "retained route", fields)
    snapshot = p.require_fields(obj["routing_snapshot"], "routing snapshot", ("raw_utf8", "sha256"))
    raw = p.require_text(snapshot["raw_utf8"], "routing snapshot.raw_utf8").encode("utf-8")
    digest = hashlib.sha256(raw).hexdigest()
    if digest != snapshot["sha256"] or digest != route["config_sha256"]:
        p.fail("retained routing configuration digest does not match its bytes")
    categories, profiles, version, coordinator = dispatch._validate_config(p.loads(raw, "routing snapshot"))
    menu = dispatch.Menu(route["config_path"], digest, raw, categories, profiles, version, coordinator)
    selection = obj["stage"]["route"]
    # A worker may use route 3 with config 5, but no stage could produce that pair.
    expected_config = {None: 2, 2: 3, 3: 4, 4: 5}[route_version]
    if version != expected_config:
        p.fail("retained stage route/config schema pairing is invalid")
    if route_version != selection.get("schema_version"):
        p.fail("retained route and stage route use mixed selection shapes")
    if route_version == 4:
        execution, expected = dispatch.resolve_stage_route(
            menu, obj["stage"].get("practice"), selection, obj["stage"]["restrictions"])
    elif tier_route:
        if "practice" in obj["stage"]:
            p.fail("historical stage routes cannot carry practice")
        execution, expected = dispatch.resolve_historical_tier_route(
            menu, selection, obj["stage"]["restrictions"])
    else:
        if "practice" in obj["stage"]:
            p.fail("historical stage routes cannot carry practice")
        execution, expected = dispatch.resolve_historical_route(menu, selection, obj["stage"]["restrictions"])
    if execution != obj["execution"] or expected != route:
        p.fail("retained execution or route does not match selected routing configuration")


def resolve_stage(contract, stage, checkout):
    from . import dispatch
    stage = validate_stage(stage, fresh=True)
    unit = stage["assignment"].get("unit")
    if unit is not None and unit != contract["unit"]:
        p.fail("stage.assignment.unit must match the immutable run unit")
    stage["assignment"]["unit"] = contract["unit"]
    restrictions = {k: dict(v) for k, v in contract.get("execution_restrictions", stage["restrictions"]).items()}
    for backend, settings in stage["restrictions"].items():
        for key, value in settings.items():
            if key in restrictions.get(backend, {}) and restrictions[backend][key] != value:
                p.fail("A stage cannot change an immutable supplied execution restriction")
        restrictions.setdefault(backend, {}).update(settings)
    stage["restrictions"] = restrictions
    contract = dict(contract, execution_restrictions=contract.get("execution_restrictions", restrictions))
    menu = dispatch.read_menu()
    execution, route = dispatch.resolve_stage_route(menu, stage["practice"], stage["route"], stage["restrictions"])
    doc = dict(contract, stage=stage, entry=stage["entry"], assignment=stage["assignment"],
               context=stage["context"], execution=execution, route=route,
               routing_snapshot={"raw_utf8": menu.raw.decode("utf-8"), "sha256": menu.digest})
    return p.resolve_request(doc, checkout)


def prepare_request(obj):
    p.require_fields(obj, "request", ("schema_version", "workspace", "record", "unit", "authority", "stage"), ("migration",))
    if type(obj["schema_version"]) is not int or obj["schema_version"] != 2:
        p.fail(MIGRATION)
    checkout = state.discover_checkout(p._absolute_path(obj["workspace"], "request.workspace"))
    record = p.canonical_record(obj["record"], checkout)
    contract = {"schema_version": 2, "workspace": checkout.workspace, "record": record,
                "unit": p._token(obj["unit"], "request.unit"),
                "authority": p._authority(obj["authority"], "request.authority")}
    if "migration" in obj:
        migration = p.require_fields(obj["migration"], "request.migration", ("run_id", "summary", "evidence"))
        p.validate_run_id(migration["run_id"])
        p.require_text(migration["summary"], "request.migration.summary")
        evidence = p._list(migration["evidence"], "request.migration.evidence", p._path_text, nonempty=True)
        retained = []
        for value in evidence:
            path = p._readable_file(value, checkout.workspace, "request.migration.evidence")
            retained.append({"path": path, "sha256": hashlib.sha256(Path(path).read_bytes()).hexdigest()})
        contract["migration"] = {**migration, "evidence": retained}
    # Registration and lookup are one atomic registry operation; caller invents no ID.
    with ownership.registry_lock(checkout).acquire(10):
        entries = state.read_registry(checkout)
        existing = next((e for e in entries if e["record"] == record), None)
        contract["body"] = existing["body"] if existing else "record-" + hashlib.sha256(record.encode()).hexdigest()[:24]
        request = resolve_stage(contract, obj["stage"], checkout)
        body = state.register_body(request)
    return checkout, body, request


def basis(body, run_id):
    record = Path(body.workspace, body.record)
    receipts = [] if run_id is None else [e for e in state.read_journal(state.Run(body, run_id)) if e["type"] == "receipt"]
    last = receipts[-1] if receipts else None
    return {"record_sha256": hashlib.sha256(record.read_bytes()).hexdigest(), "run_id": run_id,
            "receipt": last["seq"] if last else None,
            "checkpoint": last["checkpoint"]["id"] if last and last["checkpoint"] else None}


def validate_basis(run, selected, exclude=None):
    observed = basis(run.body, selected["run_id"])
    if observed != selected:
        p.fail("Stale stage selection: record or receipt changed; inspect and select again")
    entries = state.read_journal(run)
    reservations = [e for e in entries if e["type"] == "reservation" and e["invocation_id"] != exclude]
    if reservations and selected["run_id"] != run.run_id:
        p.fail("Stale stage selection: select against this run's latest receipt")
    if selected["run_id"] == run.run_id and reservations:
        if any(state.receipt_for(entries, e["invocation_id"]) is None for e in reservations):
            p.fail("An earlier stage has no settled receipt; reconcile ownership first")


def execute_stage(segment):
    from . import supervisor
    blocked = ownership.resolve_barriers(segment.body).blocked
    if blocked:
        return segment._ownership_blocked(blocked)
    if segment._stop_requested():
        return segment._stopped("Stop requested", "Explicit resume is required")
    source = segment.request.data()
    stage = source["stage"]
    validate_basis(segment.run, stage["basis"])
    ident = str(uuid.uuid4())
    directory = p.invocation_dir(segment.body.dir, segment.run.run_id, ident)
    prior = stage["basis"]
    target = state.Run(segment.body, prior["run_id"]) if prior["run_id"] else None
    receipts = state.read_journal(target) if target else []
    previous = next((e for e in receipts if e["seq"] == prior["receipt"]), None)
    doc = {"protocol_version": 2, "run_id": segment.run.run_id, "invocation_id": ident,
           "attempt_kind": "advance", "workspace": segment.body.workspace, "body": segment.body.body,
           "record": segment.body.record, "operational_dir": segment.body.dir,
           "run_dir": segment.run.dir, "invocation_dir": str(directory),
           "result_path": str(directory / p.RESULT_FILE),
           "control_socket": str(Path(segment.run.dir, p.CONTROL_SOCKET)),
           **{k: source[k] for k in ("entry", "assignment", "context", "authority", "execution", "stage", "route", "routing_snapshot")},
           "prior": {"receipt": str(state.journal_path(target, previous["seq"])) if previous else None,
                     "invocation": str(p.invocation_dir(segment.body.dir, target.run_id, previous["invocation_id"])) if previous else None,
                     "checkpoint": previous["checkpoint"] if previous else None},
           "answers": state.read_pending_answers(segment.run)}
    invocation = p.parse_invocation(p.dumps(doc))
    spec = supervisor.check_spec(segment.adapter.prepare(invocation))
    segment._hook("before_launch", invocation)
    attempt = segment._launch(invocation, spec)
    if attempt == "stopped":
        return segment._stopped("Stop requested", "No stage gate was released")
    return segment._settle(attempt, segment._supervise(attempt))


def inspect_run(run, program="weforge-run"):
    status = state.read_status(run) or state.prepared_status(run.run_id)
    entries = state.read_journal(run)
    receipts = [e for e in entries if e["type"] == "receipt"]
    last = receipts[-1] if receipts else None
    stop = ownership.stop_requested(run)
    barriers = ownership.unresolved(run.body)
    reservations = [e for e in entries if e["type"] == "reservation"]
    unsettled = [e for e in reservations if state.receipt_for(entries, e["invocation_id"]) is None]
    pending = state.read_pending_answers(run)
    questions = last["result"]["questions"] if last and last["result"] else []
    # A failed stage cannot consume prior questions or supplied answers.
    if not questions:
        prior = next((e for e in reversed(receipts) if e["result"] and e["disposition"] == "await-decision"), None)
        if prior and (pending or not any(e["outcome"] == "returned" and e["seq"] > prior["seq"] for e in receipts)):
            questions = prior["result"]["questions"]
    migration = state.read_request(run).get("migration")
    if migration and not questions and (pending or not receipts):
        historical = state.read_journal(state.Run(run.body, migration["run_id"]))
        prior = next((e for e in reversed(historical) if e["type"] == "receipt" and e["disposition"] == "await-decision"), None)
        if prior:
            questions = prior["result"]["questions"]
    next_command = [program, "resume", "--workspace", run.body.workspace, "--body", run.body.body,
                    "--run", run.run_id, "--stage", "STAGE.json"]
    if last and last["disposition"] == "fulfilled":
        next_command = None
    state_name = "stopped" if stop else status["execution_status"]
    if not unsettled and not barriers and last and state_name in ("running", "ownership-blocked"):
        state_name = "returned" if last["outcome"] == "returned" else "failed"
    if state_name in ("running", "ownership-blocked") or unsettled or barriers:
        next_action = "Inspect the retained logs and wait for settlement; recorded activity does not prove process liveness"
        next_command = None
    elif state_name == "stopped":
        next_action = "This run is stopped; explicit resume with a newly selected stage is required"
    elif last and last["outcome"] != "returned":
        next_action = "Inspect effects and retained logs, then prepare one concrete recovery stage"
    elif last and last["disposition"] == "await-decision":
        next_action = "Answer the saved question(s), then select and supply the next concrete stage"
    elif last and last["disposition"] == "continue":
        next_action = "Assess this receipt and select the next concrete stage within the endpoint"
    elif last and last["disposition"] == "fulfilled":
        next_action = "The endpoint is fulfilled; inspect its retained evidence; no next stage is selected"
        next_command = None
    else:
        next_action = "Inspect evidence and select the next concrete stage within the run endpoint"
    reason = last["reason"] if last and state_name != status["execution_status"] else status["reason"]
    if state_name == "running":
        reason = ("Recorded execution status is running: " + reason + ". Inspection reads committed "
                  "records and does not verify a live supervisor.")
    return {"schema_version": 2, "command": "inspect", "outcome": state_name,
            "workspace": run.body.workspace, "body": run.body.body, "record": run.body.record,
            "run_id": run.run_id, "contract": {k: state.read_request(run)[k] for k in ("unit", "authority")},
            "execution_status": state_name, "disposition": last["disposition"] if last else None,
            "checkpoint": last["checkpoint"] if last else None, "receipt": last,
            "stage_basis": basis(run.body, run.run_id), "stop_requested": stop,
            "questions": questions, "pending_answers": pending, "barriers": barriers,
            "unsettled_attempts": unsettled, "next_command": next_command, "reason": reason,
            "next_action": next_action,
            "observation": "Committed records only; inspection does not probe supervisor or process liveness"}


def cold_recover(body, program):
    from . import supervisor
    resolution = ownership.resolve_barriers(body)
    blocked = {e["barrier"]["invocation_id"] for e in resolution.blocked}
    for run_id in state.list_runs(body):
        run = state.Run(body, run_id)
        if state.read_request(run)["schema_version"] != 2:
            continue
        entries = state.read_journal(run)
        for entry in entries:
            if entry["type"] != "reservation" or entry["invocation_id"] in blocked or state.receipt_for(entries, entry["invocation_id"]):
                continue
            invocation = state.read_invocation(run, entry["invocation_id"])
            if invocation:
                state.record_failed(run, invocation, supervisor.ORPHAN_REASON,
                                    "Inspect uncertain effects and select a concrete recovery stage")
    return resolution.blocked
