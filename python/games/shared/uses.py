"""Which lessons help with a step: what the finished function in
games/<id>/game.py uses, and what the step's hint mentions."""

from __future__ import annotations

import ast
import functools
import re
from pathlib import Path

from games.shared.lessons import LESSONS, Lesson

GAMES = Path(__file__).resolve().parents[1]

OPERATORS = {ast.FloorDiv: "//", ast.Mod: "%", ast.Pow: "**", ast.Div: "/"}
COMPARISONS = {ast.In: "in", ast.NotIn: "not in", ast.Is: "is", ast.IsNot: "is not"}


def features(function: ast.FunctionDef) -> set[str]:
    """What a function uses, written the way lessons name it in their code:

    - kinds of syntax, by their name in the ast module: "ListComp",
      "GeneratorExp", "IfExp", "Lambda", "For", "While", "Dict", "Starred",
      "JoinedStr" (an f-string) and so on;
    - calls, such as "len()", methods, such as ".append()", and names from
      modules, such as "math.floor";
    - operators: "//", "%", "**", "/", "in", "not in", "is", "is not", and
      "a < b < c" for a chained comparison;
    - "[-1]" for an index from the end, "[i][j]" for an index into an index,
      "[a:b]" for a slice, "a, b =" for unpacking (in a for too), "return None",
      "[x] * n" and "list + list" for lists made from lists, "Record(name=)"
      for a call such as Cell(col=1, row=2), and "recursion" for a function
      that calls itself, or has a function inside it that does.
    """
    found = set()
    for node in ast.walk(function):
        found.add(type(node).__name__)
        if isinstance(node, ast.FunctionDef) and node.name in called_names(node):
            found.add("recursion")
        if isinstance(node, ast.Call):
            if isinstance(node.func, ast.Name):
                found.add(node.func.id + "()")
                if node.func.id[:1].isupper() and node.keywords:
                    found.add("Record(name=)")
            elif isinstance(node.func, ast.Attribute):
                found.add("." + node.func.attr + "()")
        elif isinstance(node, ast.Attribute) and isinstance(node.value, ast.Name):
            found.add(node.value.id + "." + node.attr)
        elif isinstance(node, ast.BinOp):
            found.add(OPERATORS.get(type(node.op), ""))
            if isinstance(node.op, ast.Mult) and isinstance(node.left, ast.List):
                found.add("[x] * n")
            if isinstance(node.op, ast.Add) and (isinstance(node.left, ast.List) or isinstance(node.right, ast.List)):
                found.add("list + list")
        elif isinstance(node, ast.Compare):
            found.update(COMPARISONS.get(type(op), "") for op in node.ops)
            if len(node.ops) > 1:
                found.add("a < b < c")
        elif isinstance(node, ast.Subscript):
            index = node.slice
            if isinstance(index, ast.Slice):
                found.add("[a:b]")
            elif isinstance(index, ast.UnaryOp) and isinstance(index.op, ast.USub):
                found.add("[-1]")
            if isinstance(node.value, ast.Subscript):
                found.add("[i][j]")
        elif isinstance(node, (ast.Assign, ast.For, ast.comprehension)):
            targets = node.targets if isinstance(node, ast.Assign) else [node.target]
            if any(isinstance(target, ast.Tuple) for target in targets):
                found.add("a, b =")
        elif isinstance(node, ast.Return) and isinstance(node.value, ast.Constant) and node.value.value is None:
            found.add("return None")
    found.discard("")
    return found


def called_names(function: ast.FunctionDef) -> set[str]:
    return {node.func.id for node in ast.walk(function) if isinstance(node, ast.Call) and isinstance(node.func, ast.Name)}


@functools.cache
def _solutions(game: str) -> dict[str, ast.FunctionDef]:
    try:
        tree = ast.parse((GAMES / game / "game.py").read_text(encoding="utf-8"))
    except (OSError, SyntaxError):
        return {}
    return {node.name: node for node in tree.body if isinstance(node, ast.FunctionDef)}


def finished_function(game: str, name: str) -> ast.FunctionDef | None:
    """The solution to a step, from games/<game>/game.py."""
    return _solutions(game).get(name)


def lessons_for(function: ast.FunctionDef | None, hint: str) -> list[Lesson]:
    """The lessons about what a function uses, or what a hint mentions."""
    found = features(function) if function else set()
    signature = ast.unparse(function.args) if function else ""
    return [
        lesson
        for lesson in LESSONS
        if found & lesson.code
        or (lesson.params and function and re.search(lesson.params, signature))
        or (lesson.hint and re.search(lesson.hint, hint))
    ]


@functools.cache
def lessons_for_step(game: str, name: str, hint: str) -> tuple[Lesson, ...]:
    """The lessons that help with the step of a game that writes name."""
    return tuple(lessons_for(finished_function(game, name), hint))
