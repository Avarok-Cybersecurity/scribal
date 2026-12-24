"""The ``scribal`` command (html2text's command-line interface)."""

import argparse
import sys
from typing import Dict

from . import _settings, config
from ._cli_options import LAST, OPTIONS, Option
from ._converter import HTML2Text
from ._version import compat_version

_SETTING_DEFAULTS = {s.name: s for s in _settings.SETTINGS}


class bcolors:
    HEADER = "\033[95m"
    OKBLUE = "\033[94m"
    OKGREEN = "\033[92m"
    WARNING = "\033[93m"
    FAIL = "\033[91m"
    ENDC = "\033[0m"
    BOLD = "\033[1m"
    UNDERLINE = "\033[4m"


def _add(parser: argparse.ArgumentParser, opt: Option) -> None:
    kind = opt.effect[0]
    if kind == "flag":
        parser.add_argument(*opt.flags, dest=opt.dest, action="store_true", help=opt.help)
        return
    if kind == "set":
        default = _settings.default(_SETTING_DEFAULTS[opt.effect[1]])
    else:
        default = getattr(config, opt.effect[1])
    metavar = opt.dest.upper()
    parser.add_argument(
        *opt.flags, dest=opt.dest, type=opt.metavar_type, default=default, metavar=metavar,
        help=opt.help,
    )


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser()
    for opt in OPTIONS:
        _add(parser, opt)
    parser.add_argument("--version", action="version", version=compat_version)
    parser.add_argument("filename", nargs="?")
    parser.add_argument("encoding", nargs="?", default="utf-8")
    for opt in LAST:
        _add(parser, opt)
    return parser


def _settings_from(args: argparse.Namespace) -> Dict[str, object]:
    values: Dict[str, object] = {}
    for opt in OPTIONS + LAST:
        kind, rest = opt.effect[0], opt.effect[1:]
        value = getattr(args, opt.dest)
        if kind == "set":
            values[rest[0]] = value
        elif kind == "flag" and value:
            values.update(zip(rest[0::2], rest[1::2]))
    return values


def main() -> None:
    args = _parser().parse_args()
    if args.filename and args.filename != "-":
        with open(args.filename, "rb") as fp:
            data = fp.read()
    else:
        data = sys.stdin.buffer.read()
    try:
        text = data.decode(args.encoding, args.decode_errors)
    except UnicodeDecodeError as err:
        warning = bcolors.WARNING + "Warning:" + bcolors.ENDC
        warning += " Use the " + bcolors.OKGREEN
        warning += "--decode-errors=ignore" + bcolors.ENDC + " flag."
        print(warning)
        raise err
    h = HTML2Text()
    for name, value in _settings_from(args).items():
        setattr(h, name, value)
    result = h.handle(text)
    sys.stdout.flush()
    sys.stdout.buffer.write(result.encode("utf-8"))
    sys.stdout.flush()
