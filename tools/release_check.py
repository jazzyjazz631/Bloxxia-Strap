#!/usr/bin/env python3
"""Small standard-library-only release artifact checker."""

import json
import struct
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
EXPECTED_CONFIG_KEYS = {
    "schema_version",
    "protocol",
    "client_exe",
    "client_year",
    "launcher_exe",
    "custom_cursor",
    "theme",
    "theme",
    "previous_registry_command",
    "previous_registry_protocol",
    "mods_dir",
    "backup_mods",
    "log_enabled",
    "extra_args",
}


def verify_config(path: Path) -> None:
    data = json.loads(path.read_text(encoding="utf-8"))
    if set(data) != EXPECTED_CONFIG_KEYS:
        missing = EXPECTED_CONFIG_KEYS - set(data)
        extra = set(data) - EXPECTED_CONFIG_KEYS
        raise ValueError(f"config keys differ, missing={sorted(missing)}, extra={sorted(extra)}")
    if data["schema_version"] != 1 or data["protocol"] != "bloxxiaclient":
        raise ValueError("unexpected config schema version or protocol")
    if data["client_year"] not in range(2018, 2025) or not isinstance(data["extra_args"], list):
        raise ValueError("client_year or extra_args has an invalid value")
    if data["theme"] not in {"light", "dark", "classic", "system"}:
        raise ValueError("theme must be light, dark, classic, or system")


def verify_icon(path: Path) -> None:
    header = path.read_bytes()[:6]
    if len(header) != 6 or header[:4] != b"\x00\x00\x01\x00" or header[4] < 1:
        raise ValueError(f"{path} is not a valid Windows icon")


def verify_pe(path: Path) -> None:
    size = path.stat().st_size
    if size > 15 * 1024 * 1024:
        raise ValueError(f"{path} is unexpectedly large for this lightweight app")
    data = path.read_bytes()
    if len(data) < 0x40 or data[:2] != b"MZ":
        raise ValueError(f"{path} is not a Windows executable")
    pe_offset = struct.unpack_from("<I", data, 0x3C)[0]
    if pe_offset + 96 > len(data) or data[pe_offset : pe_offset + 4] != b"PE\0\0":
        raise ValueError(f"{path} has an invalid PE header")
    machine, = struct.unpack_from("<H", data, pe_offset + 4)
    optional_magic, = struct.unpack_from("<H", data, pe_offset + 24)
    subsystem, = struct.unpack_from("<H", data, pe_offset + 24 + 68)
    if machine != 0x8664 or optional_magic != 0x20B or subsystem != 2:
        raise ValueError(f"{path} must be a 64-bit Windows PE executable")


def main() -> int:
    binary = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "outputs" / "bloxxia-strap.exe"
    verify_config(ROOT / "config.example.json")
    verify_icon(ROOT / "ui" / "BloxxiaStrap.UI" / "bloxxia-strap.ico")
    verify_pe(binary)
    print(f"Release artifact looks valid: {binary} ({binary.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"Release check failed: {error}", file=sys.stderr)
        raise SystemExit(1)
