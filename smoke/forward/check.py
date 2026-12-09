#!/usr/bin/env python3
"""Check that a partial impl block over a trait of another crate fails to
build in one sentence where it cannot be written: when the trait gains a
method a `forward(..)` block does not account for, and when a method takes
a receiver no arm is written for.

`smoke-forward` holds decorators over `Ledger` of `smoke-traits`, which
gains a provided method, `audit`, under the feature `smoke-traits/audit`.
The blocks that list or mark `audit` build and answer right with the
feature off and on. The block under `smoke-forward/unaccounted` neither
lists, writes nor marks it: it builds while the trait has no `audit`, and
with the feature on the build fails with one error, the sentence naming
`audit`, and nothing else.

`smoke-traits/pinned` adds `Account`, whose provided `settle` takes
`self: Pin<Box<Self>>`, a receiver no arm is written for. The blocks under
this crate's features `settled`, a plain partial impl block, and
`settled-listed`, which lists `settle` in `forward(..)`, each fail with one
error, the sentence naming `settle` and its receiver, though both are the
other crate's tokens, and the block, by its header, where the trait's
default can be left to.

`smoke-traits/merged` adds `Merge`, whose required `merge` takes an
argument that mentions `Self` where no arm can match it. The block under
this crate's feature `merged` fails with one error, the sentence naming
`merge`, its argument and the block by its header, since the sentence lands
on the block's header and nothing else there says which method it means.
Run from anywhere; it drives cargo in the repository's workspace.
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

# The opening of the sentence for `settle`, which names the method and its
# receiver as the other crate spells it.
SETTLE = (
    "`settle` takes `self: std::pin::Pin<Box<Self>>`, a receiver that is not"
    " forwarded;"
)


# The end of the sentence for `settle`, which offers the trait's default in
# the block, named by its header.
def settle_way_out(subject):
    return (
        "; leave it to the trait's default with `#[dispatch(default)] fn"
        " settle(..);` in a `#[whichever::dispatch] impl smoke_traits::Account"
        f" for {subject}` block, or write it there"
    )


# The sentence for `merge`, a required method of the other crate.
MERGE = (
    "`merge` takes `other: Option<&Self>`, which mentions `Self` where no arm"
    " can match it: only `Self`, `&Self` and `&mut Self` arguments are"
    " forwarded; write the method in a `#[whichever::dispatch] impl"
    " smoke_traits::Merge for Merged` block"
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


def one_error(features):
    """Builds with `features`, which must fail, and returns the message of
    the one error it fails with."""
    code, stderr, errors = errors_of("build", "--features", features)
    if code == 0:
        sys.exit(f"the build with {features} succeeded")
    rendered = "".join(error["rendered"] or "" for error in errors) or stderr
    if len(errors) != 1:
        sys.exit(f"with {features}, expected one error, got {len(errors)}:\n{rendered}")
    return errors[0]["message"], rendered


def main():
    passes("test")
    passes("test", "--features", "smoke-traits/audit")
    passes("test", "--features", f"{PACKAGE}/unaccounted")
    message, rendered = one_error(f"smoke-traits/audit,{PACKAGE}/unaccounted")
    if message != SENTENCE:
        sys.exit(f"expected the sentence naming `audit`, got:\n{rendered}")
    print("ok: a block that does not account for a new method fails in one sentence")
    for feature, subject in (("settled", "Settled"), ("settled-listed", "SettledListed")):
        message, rendered = one_error(f"{PACKAGE}/{feature}")
        if not message.startswith(SETTLE):
            sys.exit(f"expected the sentence naming `settle`, got:\n{rendered}")
        if not message.endswith(settle_way_out(subject)):
            sys.exit(f"expected the way out naming the block, got:\n{rendered}")
    print("ok: a receiver of another crate that is not forwarded fails in one sentence")
    message, rendered = one_error(f"{PACKAGE}/merged")
    if message != MERGE:
        sys.exit(f"expected the sentence naming `merge` and the block, got:\n{rendered}")
    print("ok: an argument of another crate no arm can match fails in one sentence")


if __name__ == "__main__":
    main()
