"""Says in Markdown what changes from one action list to another.

    python3 -I tests/surface/compare.py tests/surface/2.12.json target/master.json

The output depends only on the two lists. tests/surface/master.md is its latest output for the source that the next
CKAN release is made from, and a scheduled job fails when the output changes.
"""

import json
import pathlib
import sys


def arguments(action):
    """The names of an action's arguments, and `argument.member` for each member of one."""
    names = set(action["arguments"])
    return names | {f"{name}.{member}" for name, argument in action["arguments"].items() for member in argument.get("members", [])}


def quoted(names):
    return ", ".join(f"`{name}`" for name in sorted(names))


def section(title, lines):
    return [f"## {title}", "", *(lines or ["None."]), ""]


def comparison(old, new):
    before, after = old["actions"], new["actions"]
    both = sorted(set(before) & set(after))
    changes = {name: (arguments(before[name]), arguments(after[name])) for name in both}

    def listed(actions, names):
        described = {name: quoted(arguments(actions[name])) or "no arguments" for name in sorted(names)}
        return [f"- `{name}`{' of ' + actions[name]['plugin'] if actions[name]['plugin'] else ''}: {text}" for name, text in described.items()]

    def changed(pick):
        found = {name: pick(*sides) for name, sides in changes.items()}
        return [f"- `{name}`: {quoted(names)}" for name, names in found.items() if names]

    return [
        "# What Changes After the Latest Supported Release",
        "",
        f"The source at `{new.get('tag') or new['ref']}` compared with `{old['tag']}`, by `tests/surface/compare.py`.",
        "",
        *section("New Actions", listed(after, set(after) - set(before))),
        *section("Actions That Are Gone", listed(before, set(before) - set(after))),
        *section("New Arguments", changed(lambda old, new: new - old)),
        *section("Arguments That Are Gone", changed(lambda old, new: old - new)),
    ]


if __name__ == "__main__":
    lists = [json.loads(pathlib.Path(path).read_text()) for path in sys.argv[1:3]]
    print("\n".join(comparison(*lists)).rstrip())
