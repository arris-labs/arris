"""Localize a helical loft failure to a retained operation and worker stage."""

import argparse
import ast
import json
from hashlib import sha256
from pathlib import Path
from time import monotonic

MEASUREMENT_STEM = "helical_gear_004294_s20260505"
MEASUREMENT_BODY_SHA = (
    "9e16c9497d2b618443f1795d44065287a29d0f6b7d406ac63648db3b1cca76e6"
)
MEASUREMENT_EVENTS = [
    ("begin", "native_read"),
    ("end", "native_read"),
    ("begin", "full"),
    ("end", "full"),
    ("begin", "measure"),
]


def chain(source):
    (assign,) = [
        node for node in ast.parse(source).body if isinstance(node, ast.Assign)
    ]
    calls = []
    node = assign.value
    while isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute):
        calls.append(node)
        node = node.func.value
    return list(reversed(calls))


def operations(source):
    body_calls = {"loft", "hole", "cutBlind", "cutThruAll", "cut"}
    return [node for node in chain(source) if node.func.attr in body_calls]


def prefix(source, node):
    lines = source.splitlines(keepends=True)
    return (
        "".join(lines[: node.end_lineno - 1])
        + lines[node.end_lineno - 1][: node.end_col_offset]
        + "\n)\n\nshow_object(result)\n"
    )


def measure_oracle(source, output):
    import oracle_run

    (oracle,) = oracle_run.run_many([source], timeout=240, workers=1)
    if oracle.step is None:
        raise RuntimeError(f"Open CASCADE: {oracle.status}, {oracle.message}")
    output.with_suffix(".oracle.step").write_text(oracle.step)
    output.with_suffix(".oracle.json").write_text(
        oracle.model_dump_json(exclude={"step", "seconds"}, indent=2) + "\n"
    )


def worker_trace(kind, outcome, start, origin):
    events = []
    for line in outcome.stderr.decode("utf-8").splitlines():
        try:
            event = json.loads(line)
            event["seconds"] = event.pop("time") - origin
            events.append(event)
        except (json.JSONDecodeError, KeyError, TypeError):
            continue
    return {
        "worker": kind.name,
        "start_seconds": start - origin,
        "end_seconds": monotonic() - origin,
        "events": events,
    }


def event_stages(trace):
    return [(event["event"], event["operation"]) for event in trace["events"]]


def replay_measurement(program, oracle, original, report_file):
    """Run only the body worker on the saved result of the original program."""
    import replay_audit as audit
    from arris_gym.sandbox import Sandbox, Status, _run, _zygote

    capture = json.loads(original.read_text())
    assert capture["stem"] == program.stem == MEASUREMENT_STEM
    assert capture["timeout"] == audit.DEADLINE
    source_sha = audit.digest(original.with_suffix(".py").read_bytes())
    assert source_sha == capture["result"]["program_sha256"] == oracle.program_sha256
    assert source_sha == audit.digest(program.text.encode())
    native = original.with_suffix(".body").read_bytes()
    native_sha = audit.digest(native)
    assert native_sha == capture["body_sha256"] == MEASUREMENT_BODY_SHA
    assert capture["result"]["status"] == Status.TIMEOUT.value
    program_trace, body_trace = capture["trace"]
    assert (program_trace["worker"], body_trace["worker"]) == ("PROGRAM", "BODY")
    assert event_stages(body_trace) == MEASUREMENT_EVENTS
    budget = capture["timeout"] - body_trace["start_seconds"]
    assert 0 < budget < audit.DEADLINE

    _zygote._ENTRY = "arris_gym._helical_reduction_worker"
    with Sandbox() as sandbox:
        zygote = sandbox._live_zygote()
        kind = _zygote.JobKind.BODY
        start = monotonic()
        outcome = zygote.execute(
            kind, native, deadline=start + budget, memory=audit.MEMORY
        )
        trace = worker_trace(kind, outcome, start, start)
    verdict = _run.body_verdict(outcome, native, budget)
    assert verdict.status is Status.TIMEOUT and verdict.measures is None, verdict
    assert event_stages(trace) == MEASUREMENT_EVENTS, trace
    # Entering measure proves Gym accepted the Full report's violation and
    # unchecked counts before the watchdog stopped the worker.
    audit.save(
        report_file,
        {
            "stem": program.stem,
            "program_sha256": source_sha,
            "body_sha256": native_sha,
            "source_capture": original.stem,
            "body_budget_seconds": budget,
            "memory_bytes": audit.MEMORY,
            "status": verdict.status.value,
            "message": verdict.message,
            "full": {"ok": True, "violations": 0, "unchecked": 0},
            "trace": trace,
            "oracle": oracle.model_dump(mode="json", exclude={"step", "seconds"}),
        },
    )


def collect(stem, source, timeout, report_file):
    from arris_gym.sandbox import Dialect, Sandbox, _run, _zygote

    _zygote._ENTRY = "arris_gym._helical_reduction_worker"
    trace = []
    native = None
    clock_start = None

    with Sandbox() as sandbox:
        zygote = sandbox._live_zygote()
        run = zygote.execute

        def execute(kind, payload, **kwargs):
            nonlocal native, clock_start
            started = monotonic()
            if clock_start is None:
                clock_start = started
            outcome = run(kind, payload, **kwargs)
            trace.append(worker_trace(kind, outcome, started, clock_start))
            if kind is _zygote.JobKind.PROGRAM:
                frame = _run.program_verdict(outcome, timeout)
                native = getattr(frame, "body", None)
            return outcome

        # The parent observes frames the sandbox already received.
        zygote.execute = execute
        result = sandbox.run(source, dialect=Dialect.CQ, timeout=timeout)

    if native is not None:
        report_file.with_suffix(".body").write_bytes(native)
    recorded = result.model_dump(mode="json", exclude={"body"})
    data = {
        "stem": stem,
        "timeout": timeout,
        "trace": trace,
        "result": recorded,
        "body_sha256": sha256(native).hexdigest() if native is not None else None,
    }
    report_file.write_text(json.dumps(data, indent=2, sort_keys=True) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("frozen", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("stem")
    selection = parser.add_mutually_exclusive_group()
    selection.add_argument(
        "--through", type=int, help="include this many body-producing calls"
    )
    selection.add_argument(
        "--repeat-selector",
        type=int,
        choices=(1, 2),
        help="evaluate the first face selector on the loft",
    )
    selection.add_argument(
        "--body-only-from",
        type=Path,
        help="replay the saved 004294 full-program capture under its remaining budget",
    )
    parser.add_argument(
        "--oracle", action="store_true", help="also save the pinned oracle result"
    )
    parser.add_argument("--timeout", type=float, default=30)
    args = parser.parse_args()
    import replay_audit as audit

    gym = Path.cwd()
    package = audit.require_gym(gym)
    if not audit.has_patch(gym):
        parser.error("install the diagnostic overlay in a disposable Gym clone first")
    hashes, _ = audit.cohort(args.frozen)
    programs, oracle = audit.benchcad(gym, args.frozen, hashes)
    try:
        program = next(program for program in programs if program.stem == args.stem)
    except StopIteration:
        parser.error(f"{args.stem}: not in the pinned cohort")
    args.out.mkdir(parents=True, exist_ok=True)
    worker = Path(__file__).with_name("reduction_worker.py")
    (package / "_helical_reduction_worker.py").write_bytes(worker.read_bytes())
    if args.body_only_from is not None:
        if args.stem != MEASUREMENT_STEM or args.oracle or args.timeout != audit.DEADLINE:
            parser.error("--body-only-from uses the pinned 004294 oracle and deadline")
        replay_measurement(
            program,
            oracle[program.stem],
            args.body_only_from,
            args.out / f"{args.stem}-measure-only.json",
        )
        return
    calls = operations(program.text)
    source = program.text
    if args.through is not None:
        if not 1 <= args.through <= len(calls):
            parser.error(f"--through must be in 1..{len(calls)}")
        source = prefix(source, calls[args.through - 1])
    suffix = args.through or "full"
    if args.repeat_selector is not None:
        first_selector = next(
            node for node in chain(program.text) if node.func.attr == "faces"
        )
        selector = ast.get_source_segment(program.text, first_selector.args[0])
        source = prefix(source, calls[0]).removesuffix("show_object(result)\n")
        source += f"result.faces({selector})\n" * args.repeat_selector
        source += "show_object(result)\n"
        suffix = f"faces-{args.repeat_selector}"
    time_label = f"{args.timeout:g}".replace(".", "p")
    filename = args.out / f"{args.stem}-{suffix}-{time_label}"
    filename.with_suffix(".py").write_bytes(source.encode())
    with (package / "_helical_sources.py").open("a") as pins:
        pins.write(f"SOURCES |= {{{sha256(source.encode()).hexdigest()!r}}}\n")
    collect(args.stem, source, args.timeout, filename.with_suffix(".json"))
    if args.oracle:
        measure_oracle(source, filename)


if __name__ == "__main__":
    main()
