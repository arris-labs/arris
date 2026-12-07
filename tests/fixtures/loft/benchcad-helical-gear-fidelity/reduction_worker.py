"""Instrument a disposable Gym worker for localization of helical loft residuals."""

import json
import sys
import time
from functools import wraps

from arris_gym import _helical_diagnostic
from arris_gym.cq import Workplane
from arris_gym.reward import _job
from arris_gym.sandbox._zygote import JobKind, main, register

_OPERATIONS = (
    "loft",
    "hole",
    "cutBlind",
    "cutThruAll",
    "cut",
    "faces",
    "workplane",
    "extrude",
    "transformed",
)
_call = _helical_diagnostic.call


def mark(event, operation):
    print(
        json.dumps({"event": event, "operation": operation, "time": time.monotonic()}),
        file=sys.stderr,
        flush=True,
    )


def traced(method):
    @wraps(method)
    def operation(self, *args, **kwargs):
        direct = sys._getframe(1).f_code.co_filename == "<program>"
        if direct:
            mark("begin", method.__name__)
        result = method(self, *args, **kwargs)
        if direct:
            mark("end", method.__name__)
        return result

    return operation


def call(stage, operation, *args):
    mark("begin", stage)
    result = _call(stage, operation, *args)
    mark("end", stage)
    return result


if __name__ == "__main__":
    for name in _OPERATIONS:
        setattr(Workplane, name, traced(getattr(Workplane, name)))
    _helical_diagnostic.call = call
    register(JobKind.SCORE, _job.execute)
    sys.exit(main(sys.argv))
