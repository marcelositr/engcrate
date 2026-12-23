#!/usr/bin/env python3
"""Validate Phase 0 JSON Schemas and fictitious Markdown fixtures."""
from __future__ import annotations

import json
import re
from pathlib import Path

import yaml
from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "examples" / "valid"


def load_schema(path: Path) -> dict:
    schema = json.loads(path.read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(schema)
    return schema


def frontmatter(path: Path) -> dict:
    text = path.read_text(encoding="utf-8")
    if not text.startswith("---\n"):
        raise ValueError(f"{path.relative_to(ROOT)}: missing YAML frontmatter opener")
    parts = text.split("---", 2)
    if len(parts) != 3 or parts[0] != "":
        raise ValueError(f"{path.relative_to(ROOT)}: malformed YAML frontmatter")
    data = yaml.safe_load(parts[1])
    if not isinstance(data, dict):
        raise ValueError(f"{path.relative_to(ROOT)}: frontmatter must be a mapping")
    return data


def validate_documents() -> int:
    schema = load_schema(ROOT / "schemas" / "document.schema.json")
    validator = Draft202012Validator(schema, format_checker=FormatChecker())
    files = sorted(FIXTURES.rglob("*.md"))
    expected = {
        "capture", "project-state", "decision", "project-note",
        "reference", "map", "runbook", "postmortem",
    }
    seen: set[str] = set()
    for path in files:
        data = frontmatter(path)
        errors = sorted(validator.iter_errors(data), key=lambda error: list(error.path))
        if errors:
            first = errors[0]
            raise ValueError(
                f"{path.relative_to(ROOT)}: schema error at {list(first.path)}: {first.message}"
            )
        seen.add(data["type"])
    if seen != expected:
        raise ValueError(f"fixture type coverage mismatch: expected {sorted(expected)}, got {sorted(seen)}")
    return len(files)


def validate_instance_metadata() -> None:
    schema = load_schema(ROOT / "schemas" / "instance.schema.json")
    data = json.loads((FIXTURES / ".engcrate" / "instance.json").read_text(encoding="utf-8"))
    Draft202012Validator(schema, format_checker=FormatChecker()).validate(data)


def validate_instance_registry() -> None:
    schema = load_schema(ROOT / "schemas" / "registry.schema.json")
    data = json.loads((FIXTURES / "registry.json").read_text(encoding="utf-8"))
    Draft202012Validator(schema, format_checker=FormatChecker()).validate(data)
    ids = [item["instance_id"] for item in data["instances"]]
    paths = [item["path"] for item in data["instances"]]
    if len(ids) != len(set(ids)):
        raise ValueError("examples/valid/registry.json: duplicate instance_id")
    if len(paths) != len(set(paths)):
        raise ValueError("examples/valid/registry.json: duplicate instance path")
    if data.get("active_instance_id") is not None and data["active_instance_id"] not in ids:
        raise ValueError("examples/valid/registry.json: active_instance_id is not registered")


def validate_relative_links() -> int:
    count = 0
    pattern = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
    for path in FIXTURES.rglob("*.md"):
        for target in pattern.findall(path.read_text(encoding="utf-8")):
            if re.match(r"^[a-zA-Z][a-zA-Z0-9+.-]*:", target) or target.startswith("#"):
                continue
            target_path = (path.parent / target.split("#", 1)[0]).resolve()
            if not target_path.is_relative_to(FIXTURES.resolve()):
                raise ValueError(f"{path.relative_to(ROOT)}: link escapes fixture root: {target}")
            if not target_path.exists():
                raise ValueError(f"{path.relative_to(ROOT)}: unresolved relative link: {target}")
            count += 1
    return count


if __name__ == "__main__":
    total = validate_documents()
    validate_instance_metadata()
    validate_instance_registry()
    links = validate_relative_links()
    print(f"Validated {total} Markdown fixtures against schemas/document.schema.json")
    print("Validated instance metadata against schemas/instance.schema.json")
    print("Validated local instance registry against schemas/registry.schema.json")
    print(f"Resolved {links} relative Markdown links inside the fixture root")
