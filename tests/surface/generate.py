"""Writes the action list of each supported CKAN release, read from the CKAN source at the release's tag.

    python3 -I tests/surface/generate.py                 every release of tests/releases.toml
    python3 -I tests/surface/generate.py 2.12            only the named ones
    python3 -I tests/surface/generate.py --ref refs/heads/master master.json    any other source, to the named file

The source is downloaded to target/ckan-source/ and only parsed, never imported or run. The output depends only on the
source, so a second run doesn't change any file.

We look for arguments in three places, and the list says where each was found: the `:param:` lines of the docstring,
the validation schema, and the lookups that the action's code makes in its input. A schema entry that CKAN only ignores
or only refuses isn't an argument unless the docstring names it. `members` are the fields of an argument that's an
object or a list of objects.
"""

import ast
import dataclasses
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
RELEASES = ROOT / "tests" / "releases.toml"
SURFACE = ROOT / "tests" / "surface"
SOURCES = ROOT / "target" / "ckan-source"
DOWNLOADS = "https://codeload.github.com/ckan/ckan/tar.gz/"

# Arguments the action hands to code outside the action modules: the file that reads them, and the arguments.
READ_ELSEWHERE = {
    "resource_create": ("ckan/lib/uploader.py", ["upload", "clear_upload"]),
    "resource_update": ("ckan/lib/uploader.py", ["upload", "clear_upload"]),
    "resource_patch": ("ckan/lib/uploader.py", ["upload", "clear_upload"]),
}
# The resource actions put their input among the resources of its dataset, so it's the dataset's schema that validates
# it.
VALIDATED_ELSEWHERE = {
    "resource_create": "default_resource_schema",
    "resource_update": "default_update_resource_schema",
    "resource_patch": "default_update_resource_schema",
}
# Files with the methods an action asks for its schema, as in `package_plugin.create_package_schema()`.
SCHEMA_METHODS = ["ckan/lib/plugins.py", "ckan/lib/api_token.py"]


# A schema entry whose validators only ignore the value or only refuse it.
NO_EFFECT = "no effect"


class Entries(dict):
    """The keys of a schema, each with its members if it's a schema itself, with NO_EFFECT, or with None."""


def download(ref, name):
    """Unpacks the source at `ref` into a directory of its own, once."""
    directory = SOURCES / name
    if (directory / ".complete").exists():
        return directory
    shutil.rmtree(directory, ignore_errors=True)
    directory.mkdir(parents=True)
    archive = SOURCES / f"{name}.tar.gz"
    subprocess.run(["curl", "-fsSL", "--retry", "3", "-o", str(archive), DOWNLOADS + ref], check=True)
    subprocess.run(["tar", "-xzf", str(archive), "--strip-components", "1", "-C", str(directory)], check=True)
    archive.unlink()
    (directory / ".complete").touch()
    return directory


def functions(path):
    """The top-level functions of a file by name."""
    if not path.exists():
        return {}
    return {node.name: node for node in ast.parse(path.read_text()).body if isinstance(node, ast.FunctionDef)}


class Module:
    """An action module: its own functions, and what it imports by name."""

    def __init__(self, path):
        self.functions = functions(path)
        imports = [node for node in ast.parse(path.read_text()).body if isinstance(node, ast.ImportFrom)]
        self.imported = {alias.asname or alias.name: (node.module, alias.name) for node in imports for alias in node.names}

    def find(self, name, modules):
        """The function this module calls by this name and the action module that defines it, or None for both."""
        if name in self.functions:
            return self, self.functions[name]
        module, original = self.imported.get(name, (None, None))
        return modules[module].find(original, modules) if module in modules else (None, None)


def called_name(call):
    """The last part of the name that a call calls: `default_user_schema` in `ckan.logic.schema.default_user_schema()`."""
    if isinstance(call.func, ast.Attribute):
        return call.func.attr
    return call.func.id if isinstance(call.func, ast.Name) else ""


def text(node):
    """The value of a string literal, otherwise None."""
    return node.value if isinstance(node, ast.Constant) and isinstance(node.value, str) else None


def merged(schemas):
    """One schema with the entries of all of them."""
    result = Entries()
    for schema in schemas:
        for key, entry in schema.items():
            known = result.get(key, NO_EFFECT)
            if isinstance(known, Entries) and isinstance(entry, Entries):
                result[key] = merged([known, entry])
            elif known == NO_EFFECT or isinstance(entry, Entries):
                result[key] = entry
    return result


class Schemas:
    """Reads the validation schemas a source defines, following the calls between them."""

    def __init__(self, source):
        self.source = source
        modules = [*source.glob("ckan/logic/schema.py"), *source.glob("ckan/logic/schema/*.py")]
        self.core = {name: node for path in modules for name, node in functions(path).items()}
        self.methods = {}
        for path in [source / file for file in SCHEMA_METHODS]:
            tree = ast.parse(path.read_text())
            for node in ast.walk(tree):
                if isinstance(node, ast.FunctionDef) and "schema" in node.name:
                    self.methods.setdefault(node.name, []).append(node)

    def of_plugin(self, plugin):
        """The schema functions an action module sees: those of its own plugin first."""
        own = functions(self.source / "ckanext" / plugin / "logic" / "schema.py") if plugin else {}
        return {**self.core, **own}

    def called(self, name, scope):
        """The schema that a function or a method with this name returns, or None if there isn't one."""
        if name in scope:
            return self.returned(scope[name], scope)
        if name in self.methods:
            return merged([self.returned(node, scope) for node in self.methods[name]])
        return None

    def returned(self, function, scope):
        """What a schema function returns: its literals and calls, with the changes it makes to them."""
        variables = {}
        results = []
        for statement in ast.walk(function):
            # ast.walk visits the statements of a block in order, and schema functions have no other nesting.
            if isinstance(statement, (ast.Assign, ast.AnnAssign)) and statement.value is not None:
                target = statement.targets[0] if isinstance(statement, ast.Assign) else statement.target
                if isinstance(target, ast.Name):
                    value = self.value(statement.value, scope, variables)
                    if value is not None:
                        variables[target.id] = value
                elif isinstance(target, ast.Subscript) and isinstance(target.value, ast.Name) and text(target.slice):
                    if target.value.id in variables:
                        variables[target.value.id][text(target.slice)] = self.entry(statement.value, scope, variables)
            elif isinstance(statement, ast.Expr) and isinstance(statement.value, ast.Call):
                call = statement.value
                owner = call.func.value if isinstance(call.func, ast.Attribute) else None
                if called_name(call) == "update" and isinstance(owner, ast.Name) and owner.id in variables:
                    variables[owner.id].update(self.value(call.args[0], scope, variables) or {})
            elif isinstance(statement, ast.Return) and statement.value is not None:
                results.append(self.value(statement.value, scope, variables) or Entries())
        return merged(results)

    def value(self, node, scope, variables):
        """The schema an expression evaluates to, or None if it's something else."""
        if isinstance(node, ast.Dict):
            return Entries({text(key): self.entry(value, scope, variables) for key, value in zip(node.keys, node.values) if key and text(key)})
        if isinstance(node, ast.Name):
            return variables.get(node.id)
        if isinstance(node, ast.Call):
            found = self.called(called_name(node), scope)
            if found is not None:
                return found
        # `context.get('schema', default)`, `cast(Schema, value)`, `context.get('schema') or default`.
        if isinstance(node, (ast.BoolOp, ast.IfExp)) or (isinstance(node, ast.Call) and called_name(node) in ("get", "cast")):
            parts = node.args if isinstance(node, ast.Call) else ast.iter_child_nodes(node)
            found = [value for value in (self.value(part, scope, variables) for part in parts) if value]
            return merged(found) if found else None
        return None

    def entry(self, node, scope, variables):
        """An entry that is a schema, or what a list of validators amounts to."""
        if isinstance(node, ast.List):
            names = [part.id if isinstance(part, ast.Name) else None for part in node.elts]
            return NO_EFFECT if names in (["ignore"], ["empty"]) else None
        return self.value(node, scope, variables)


class Reader:
    """Collects the arguments of one action."""

    def __init__(self, scope, schemas, modules, everything):
        self.scope = scope
        self.schemas = schemas
        self.modules = modules
        self.everything = everything
        self.documented = []
        self.looked_up = []
        self.schema = []

    def read(self, module, function, bound):
        """Reads one function of a module and follows the calls it passes its input to."""
        inputs, carriers, variables = {input_of(function)}, set(), dict(bound)
        for decorator in function.decorator_list:
            if isinstance(decorator, ast.Call) and called_name(decorator) == "validate":
                name = decorator.args[0]
                self.validated(self.schemas.called(name.attr if isinstance(name, ast.Attribute) else name.id, self.scope))
        for node in statements(function):
            if isinstance(node, (ast.Assign, ast.AnnAssign)) and node.value is not None:
                target = node.targets[0] if isinstance(node, ast.Assign) else node.target
                if isinstance(target, ast.Name):
                    if copies(node.value, inputs):
                        inputs.add(target.id)
                    else:
                        inputs.discard(target.id)
                    found = self.schemas.value(node.value, self.scope, variables)
                    if found is not None:
                        variables[target.id] = merged([variables.get(target.id, Entries()), found])
            if isinstance(node, ast.Call):
                self.call(module, node, inputs, carriers, variables)
            elif isinstance(node, ast.Subscript) and isinstance(node.ctx, ast.Load) and is_one_of(node.value, inputs):
                self.look_up(text(node.slice))
            elif isinstance(node, ast.Compare) and is_one_of(node.comparators[0], inputs):
                self.look_up(text(node.left))

    def call(self, module, node, inputs, carriers, variables):
        name = called_name(node)
        home, helper = module.find(name, self.modules)
        first = node.args[0] if node.args else None
        if isinstance(node.func, ast.Attribute) and isinstance(node.func.value, ast.Name):
            if node.func.value.id in inputs and name in ("get", "pop"):
                self.look_up(text(first))
            elif name == "update" and is_one_of(first, inputs):
                carriers.add(node.func.value.id)
        if name in ("get_or_bust", "_get_or_bust") and is_one_of(first, inputs):
            wanted = node.args[1]
            for part in wanted.elts if isinstance(wanted, ast.List) else [wanted]:
                self.look_up(text(part))
        elif name == "update_data_dict" and is_one_of(first, inputs):
            for part in node.args[1:]:
                self.look_up(text(part))
        elif name in ("_validate", "validate", "navl_validate") and is_one_of(first, inputs):
            self.validated(self.schemas.value(node.args[1], self.scope, variables))
        elif name == "plugin_validate" and is_one_of(node.args[2], inputs):
            self.validated(self.schemas.value(node.args[3], self.scope, variables))
        elif helper and len(node.args) > 1 and is_one_of(node.args[1], inputs):
            bound = {}
            for parameter, argument in zip(helper.args.args, node.args):
                found = self.schemas.value(argument, self.scope, variables)
                if found:
                    bound[parameter.arg] = found
            self.read(home, helper, bound)
        elif isinstance(node.func, ast.Call) and called_name(node.func) in ("_get_action", "get_action"):
            target = text(node.func.args[0])
            if target in self.everything and len(node.args) > 1 and is_one_of(node.args[1], inputs | carriers):
                action = self.everything[target]
                other = Reader(action.scope, self.schemas, self.modules, self.everything)
                other.read(action.module, action.function, {})
                self.documented += documented(action.function, self.everything) + other.documented
                self.looked_up += other.looked_up
                self.schema += other.schema

    def look_up(self, name):
        if name and not name.startswith("__"):
            self.looked_up.append(name)

    def validated(self, schema):
        self.schema.append(schema or Entries())


def statements(function):
    """Every node of a function, in source order."""
    nodes = [node for node in ast.walk(function) if hasattr(node, "lineno")]
    return sorted(nodes, key=lambda node: (node.lineno, node.col_offset))


def is_one_of(node, names):
    return isinstance(node, ast.Name) and node.id in names


def copies(node, inputs):
    """Whether an expression is a copy of the input: `dict(data_dict)`, `data_dict.copy()` or `cast(X, data_dict)`."""
    if not isinstance(node, ast.Call):
        return False
    if called_name(node) in ("dict", "deepcopy", "cast"):
        return bool(node.args) and is_one_of(node.args[-1], inputs)
    return called_name(node) == "copy" and isinstance(node.func, ast.Attribute) and is_one_of(node.func.value, inputs)


def documented(function, everything, seen=()):
    """The `:param:` names of a docstring, and those of the action it refers to for more parameters."""
    lines = (ast.get_docstring(function) or "").splitlines()
    # Some docstrings also describe the result with `:param:` lines, under a heading of their own.
    end = next((n for n, line in enumerate(lines) if re.match(r"\**(Results|Response)\b.*:\**$", line.strip())), len(lines))
    names = re.findall(r":param\s+(?:[\w\[\], ]+?\s+)?([\w.]+):", "\n".join(lines[:end]))
    further = re.search(r"further parameters see\s+:py:func:`~?[\w.]*?(\w+)`", "\n".join(lines))
    if further and further[1] in everything and further[1] not in seen:
        names += documented(everything[further[1]].function, everything, (*seen, further[1]))
    return names


def input_of(function):
    """The name of the parameter that holds the input of an action or one of its helpers, usually `data_dict`."""
    return function.args.args[1].arg


def is_action(node):
    """Whether a function of an action module is an action: public, with a context and an input of any name."""
    parameters = [argument.arg for argument in node.args.args]
    return not node.name.startswith("_") and len(parameters) == 2 and parameters[0] == "context"


@dataclasses.dataclass
class Action:
    """An action: the function, the module that defines it, and the schema functions that module sees."""

    function: ast.FunctionDef
    module: Module
    scope: dict


def check_nothing_is_missed(path, module):
    """Stops at a public function of a core action module that we don't take for an action: CKAN registers them all."""
    missed = [name for name, node in module.functions.items() if not name.startswith("_") and not is_action(node)]
    if missed:
        raise SystemExit(f"{path} has functions that look like no action: {', '.join(missed)}")


def read_actions(source):
    """Every action of a source with its plugin and arguments."""
    schemas = Schemas(source)
    paths = sorted([*source.glob("ckan/logic/action/*.py"), *source.glob("ckanext/*/logic/action.py")])
    parsed = {path: Module(path) for path in paths if not path.parts[-3].startswith("example")}
    modules = {".".join(path.relative_to(source).with_suffix("").parts): module for path, module in parsed.items()}
    plugin_of = {path: None if path.is_relative_to(source / "ckan") else path.parts[-3] for path in parsed}
    everything = {
        name: Action(node, module, schemas.of_plugin(plugin_of[path]))
        for path, module in parsed.items()
        for name, node in module.functions.items()
        if is_action(node)
    }
    actions = {}
    for path, module in parsed.items():
        if plugin_of[path] is None and path.name != "__init__.py":
            check_nothing_is_missed(path, module)
        for name, node in module.functions.items():
            if not is_action(node):
                continue
            reader = Reader(everything[name].scope, schemas, modules, everything)
            reader.read(module, node, {})
            decorators = {ast.unparse(decorator).rpartition(".")[2] for decorator in node.decorator_list}
            actions[name] = {
                "plugin": plugin_of[path],
                "module": str(path.relative_to(source)),
                # CKAN marks every action of its `get` module this way, and any other one only through the decorator.
                "side_effect_free": path.name == "get.py" or "side_effect_free" in decorators,
                "arguments": arguments(name, node, reader, everything, source),
            }
    return dict(sorted(actions.items()))


def arguments(name, node, reader, everything, source):
    found = {}
    for argument in documented(node, everything) + reader.documented:
        found.setdefault(argument, set()).add("docstring")
    if name in VALIDATED_ELSEWHERE:
        reader.validated(reader.schemas.called(VALIDATED_ELSEWHERE[name], reader.scope))
    schema = merged(reader.schema)
    for argument, entry in schema.items():
        if not argument.startswith("__") and (entry != NO_EFFECT or argument in found):
            found.setdefault(argument, set()).add("schema")
    for argument in reader.looked_up:
        if schema.get(argument) != NO_EFFECT or argument in found:
            found.setdefault(argument, set()).add("code")
    file, elsewhere = READ_ELSEWHERE.get(name, (None, []))
    for argument in elsewhere:
        if f"'{argument}'" not in (source / file).read_text() and f'"{argument}"' not in (source / file).read_text():
            raise SystemExit(f"{file} no longer reads {argument}, which {name} is said to take")
        found.setdefault(argument, set()).add(file)
    result = {}
    for argument in sorted(found):
        result[argument] = {"found_in": sorted(found[argument])}
        entry = schema.get(argument)
        if isinstance(entry, Entries):
            result[argument]["members"] = sorted(key for key, value in entry.items() if value != NO_EFFECT and not key.startswith("__"))
    return result


def write(path, header, source):
    path.write_text(json.dumps({**header, "actions": read_actions(source)}, indent=2) + "\n")


def report(lists):
    """One line for each list, and the number of distinct actions."""
    for name, actions in lists.items():
        plugins = {}
        for action in actions.values():
            plugins[action["plugin"] or "core"] = plugins.get(action["plugin"] or "core", 0) + 1
        print(f"{name}: {len(actions)} actions ({', '.join(f'{count} {plugin}' for plugin, count in sorted(plugins.items()))})")
    print(f"distinct: {len(set().union(*lists.values()))}")


def main(arguments):
    if arguments[:1] == ["--ref"]:
        _, ref, output = arguments
        source = download(ref, re.sub(r"[^\w.]+", "-", ref))
        write(pathlib.Path(output), {"ref": ref}, source)
        report({ref: json.loads(pathlib.Path(output).read_text())["actions"]})
        return
    releases = tomllib.loads(RELEASES.read_text())["release"]
    wanted = [release for release in releases if not arguments or release["name"] in arguments]
    for release in wanted:
        source = download(f"refs/tags/{release['tag']}", release["tag"])
        header = {"release": release["name"], "version": release["version"], "tag": release["tag"]}
        write(SURFACE / f"{release['name']}.json", header, source)
    report({release["name"]: json.loads((SURFACE / f"{release['name']}.json").read_text())["actions"] for release in wanted})


if __name__ == "__main__":
    main(sys.argv[1:])
