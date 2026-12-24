"""Runs the code it reads from stdin, for playground.py, and writes what
happened as JSON: what print() printed, the value of the last line if that
is an expression, or the error. It runs in a Python of its own, started with
-I, so it uses nothing but the standard library."""

import ast
import json
import sys
import traceback
import types

#: How many characters of printed text and of the value to keep.
PRINTED_LIMIT = 20_000
VALUE_LIMIT = 2_000
NAME = "<playground>"


class Printed:
    """Stands in for sys.stdout, keeping the first PRINTED_LIMIT characters."""

    def __init__(self) -> None:
        self.parts: list[str] = []
        self.size = 0

    def write(self, text: str) -> int:
        if self.size < PRINTED_LIMIT:
            self.parts.append(text[: PRINTED_LIMIT - self.size])
        self.size += len(text)
        return len(text)

    def flush(self) -> None:
        pass


def shown(value: object) -> str:
    text = repr(value)
    return text if len(text) <= VALUE_LIMIT else text[:VALUE_LIMIT] + "…"


def describe(error: BaseException) -> str:
    if isinstance(error, RecursionError):
        message = "RecursionError: a function kept calling itself and never stopped"
    else:
        message = f"{type(error).__name__}: {error}" if str(error) else type(error).__name__
    lines = [frame.lineno for frame in traceback.extract_tb(error.__traceback__) if frame.filename == NAME]
    return f"{message} (line {lines[-1]})" if lines else message


def limit_memory() -> None:
    """Makes a list too big for the computer an error instead of a frozen computer."""
    try:
        import resource

        resource.setrlimit(resource.RLIMIT_AS, (2**30, 2**30))
    except (ImportError, ValueError, OSError):
        pass


def is_value(statement: ast.stmt) -> bool:
    """Whether a line has a value to show: an expression, but not a call of
    print(), whose None would only get in the way."""
    if not isinstance(statement, ast.Expr):
        return False
    call = statement.value
    return not (isinstance(call, ast.Call) and isinstance(call.func, ast.Name) and call.func.id == "print")


def run(code: str) -> dict:
    result: dict = {"printed": [], "value": None, "error": None}
    try:
        tree = ast.parse(code, NAME)
    except SyntaxError as error:
        result["error"] = f"This isn't Python the computer understands: {error.msg} (line {error.lineno})"
        return result
    last = tree.body.pop() if tree.body and is_value(tree.body[-1]) else None
    # A module of its own, so that classes made in the code know where they live.
    module = types.ModuleType("playground")
    sys.modules["playground"] = module
    printed = Printed()
    real_stdout = sys.stdout
    sys.stdout = printed
    try:
        exec(compile(tree, NAME, "exec"), module.__dict__)
        if last is not None:
            value = eval(compile(ast.Expression(last.value), NAME, "eval"), module.__dict__)
            result["value"] = shown(value)
    except BaseException as error:  # The code may raise anything, even SystemExit.
        result["error"] = describe(error)
    finally:
        sys.stdout = real_stdout
    result["printed"] = "".join(printed.parts).splitlines()
    return result


def main() -> None:
    limit_memory()
    sys.stdin.reconfigure(encoding="utf-8")
    code = sys.stdin.read()
    sys.stdout.write(json.dumps(run(code)))


if __name__ == "__main__":
    main()
