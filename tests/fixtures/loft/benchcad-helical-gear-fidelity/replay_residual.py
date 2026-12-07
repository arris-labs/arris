"""Localize a helical loft failure to a retained operation and worker stage."""

import argparse
import ast
import json
from hashlib import sha256
from pathlib import Path
from time import monotonic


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
            events = []
            for line in outcome.stderr.decode("utf-8").splitlines():
                try:
                    event = json.loads(line)
                    event["seconds"] = event.pop("time") - clock_start
                    events.append(event)
                except (json.JSONDecodeError, KeyError, TypeError):
                    continue
            trace.append(
                {
                    "worker": kind.name,
                    "start_seconds": started - clock_start,
                    "end_seconds": monotonic() - clock_start,
                    "events": events,
                }
            )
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
    programs, _ = audit.benchcad(gym, args.frozen, hashes)
    try:
        program = next(program for program in programs if program.stem == args.stem)
    except StopIteration:
        parser.error(f"{args.stem}: not in the pinned cohort")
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
    args.out.mkdir(parents=True, exist_ok=True)
    time_label = f"{args.timeout:g}".replace(".", "p")
    filename = args.out / f"{args.stem}-{suffix}-{time_label}"
    filename.with_suffix(".py").write_bytes(source.encode())
    worker = Path(__file__).with_name("reduction_worker.py")
    (package / "_helical_reduction_worker.py").write_bytes(worker.read_bytes())
    with (package / "_helical_sources.py").open("a") as pins:
        pins.write(f"SOURCES |= {{{sha256(source.encode()).hexdigest()!r}}}\n")
    collect(args.stem, source, args.timeout, filename.with_suffix(".json"))
    if args.oracle:
        measure_oracle(source, filename)


if __name__ == "__main__":
    main()
