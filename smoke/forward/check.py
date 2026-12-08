#!/usr/bin/env python3
"""Check that a block with `forward(..)` fails to build when its trait, in
another crate, gains a method the block does not account for.

`smoke-forward` holds decorators over `Ledger` of `smoke-traits`, which
gains a provided method, `audit`, under the feature `smoke-traits/audit`.
The blocks that list or mark `audit` build and answer right with the
feature off and on. The block under `smoke-forward/unaccounted` neither
lists, writes nor marks it: it builds while the trait has no `audit`, and
with the feature on the build fails with one error, the sentence naming
`audit`, and nothing else. Run from anywhere; it drives cargo in the
repository's workspace.
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = "smoke-forward"
SENTENCE = (
    "`audit` is a method of `Ledger` that this block does not write, mark or"
    " list, and `forward(..)` has the block account for every method; list"
    " it to forward it as it is, write it in the block, or leave a provided"
    " method to the trait's default with `#[dispatch(default)]`"
)


def cargo(*arguments):
    return subprocess.run(
        ["cargo", *arguments], cwd=ROOT, capture_output=True, text=True
    )


def passes(*arguments):
    result = cargo(*arguments, "-p", PACKAGE)
    if result.returncode != 0:
        sys.exit(f"`cargo {' '.join(arguments)}` failed:\n{result.stderr}")


def errors_of(*arguments):
    """Runs the build and returns its exit code and the rendered errors
    rustc gave for the package."""
    result = cargo(*arguments, "-p", PACKAGE, "--message-format=json")
    errors = []
    for line in result.stdout.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        if message.get("reason") != "compiler-message":
            continue
        diagnostic = message["message"]
        if diagnostic["level"].startswith("error"):
            errors.append(diagnostic)
    return result.returncode, result.stderr, errors


def main():
    passes("test")
    passes("test", "--features", "smoke-traits/audit")
    passes("test", "--features", f"{PACKAGE}/unaccounted")
    code, stderr, errors = errors_of(
        "build", "--features", f"smoke-traits/audit,{PACKAGE}/unaccounted"
    )
    if code == 0:
        sys.exit("the block that does not account for `audit` built")
    rendered = "".join(error["rendered"] or "" for error in errors) or stderr
    if len(errors) != 1:
        sys.exit(f"expected one error, got {len(errors)}:\n{rendered}")
    if errors[0]["message"] != SENTENCE:
        sys.exit(f"expected the sentence naming `audit`, got:\n{rendered}")
    print("ok: a block that does not account for a new method fails in one sentence")


if __name__ == "__main__":
    main()
