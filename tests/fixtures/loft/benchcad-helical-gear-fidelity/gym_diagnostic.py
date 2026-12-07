"""Private hooks installed in the disposable, pinned Gym tree by replay_audit."""

import hashlib
import json
from dataclasses import asdict

from ._helical_polygon import LoftCorrespondenceError, loft_polygons
from ._helical_sources import SOURCES

# The zygote starts a fresh program worker for each classify call.
_active = False
_MARKER = "helical-loft-audit "


def select(text):
    global _active
    _active = (
        hashlib.sha256(text.encode("utf-8", "surrogatepass")).hexdigest() in SOURCES
    )


def loft(sections, closed_path):
    """Build the selected straight sections in their own placed planes."""
    if not _active or len(sections) != 3:
        return None
    if not all(
        type(section) is closed_path
        and section.vertices is not None
        and not section.holes
        for section in sections
    ):
        return None

    from arris.build import default_model

    try:
        solid, _ = loft_polygons(
            [(section.plane, section.vertices) for section in sections], default_model()
        )
    except LoftCorrespondenceError as error:
        raise StageError(
            "build",
            type(error).__name__,
            str(error),
            operation="loft",
            reason=error.reason,
            section=error.section,
            candidates=[asdict(candidate) for candidate in error.candidates],
            score_gap=error.score_gap,
        ) from error
    return solid


class StageError(RuntimeError):
    def __init__(self, stage, kind, message, **detail):
        super().__init__(message)
        self.detail = {"stage": stage, "kind": kind, "message": message, **detail}

    def wire(self):
        return _MARKER + json.dumps(self.detail, sort_keys=True)


def decode(message):
    if message.startswith(_MARKER):
        return json.loads(message[len(_MARKER) :])
    return None


def call(stage, operation, *args):
    """Use the original Gym operation and retain the failing stage and error type."""
    try:
        return operation(*args)
    except Exception as error:
        from arris import ArrisError, BodyRejectedError
        from arris_gym.sandbox._program import refusal_of

        detail = {}
        if isinstance(error, BodyRejectedError):
            detail["violations"] = [str(row) for row in error.report.violations]
        if isinstance(error, ArrisError):
            detail["entities"] = refusal_of(error).entities
        raise StageError(stage, type(error).__name__, str(error), **detail) from error


def full(report):
    violations = [str(row) for row in report.violations]
    unchecked = [str(row) for row in report.unchecked]
    if not report.ok or violations or unchecked or report.euler is None:
        kind = (
            "FullViolation"
            if violations
            else "FullUnchecked"
            if unchecked
            else "FullReport"
        )
        raise StageError(
            "full",
            kind,
            "native read-back did not pass Full",
            violations=violations,
            unchecked=unchecked,
        )


def build_detail(error, kind):
    """Retain the program source line on a downstream operation refusal."""
    if not _active:
        return None
    line = None
    operation = None
    trace = error.__traceback__
    while trace is not None:
        code = trace.tb_frame.f_code
        if code.co_filename == "<program>":
            line = trace.tb_lineno
        if operation is None and code.co_qualname.startswith("Workplane."):
            operation = code.co_name
        trace = trace.tb_next
    return StageError("build", kind, str(error), line=line, operation=operation).wire()
