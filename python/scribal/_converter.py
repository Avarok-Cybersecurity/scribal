"""``HTML2Text``: the converter class. Settings are plain attributes; each parser call reads
them once and hands them, with the input, to the Rust core."""

import html.parser
import operator
from typing import Any, Dict, List, Optional, Tuple, Union

from . import _parser, _scribal, _settings, config
from ._typing import OutCallback

_setting_values = operator.attrgetter(*_settings.NAMES)
_changed_unifiable = _settings.changed_unifiable
_current_digit_limit = _settings.current_digit_limit
_LIMIT_WORDING = _settings.LIMIT_WORDING


def _read_settings(h: "HTML2Text") -> Tuple[Any, ...]:
    """An instance's setting values in ``NAMES`` order, then any changed entity table and the
    interpreter's digit limit: what the extension reads at the start of each call."""
    return _setting_values(h) + (_changed_unifiable(), _current_digit_limit(), _LIMIT_WORDING)

_SCRIPT_SPLIT = "</' + 'script>"


def _force_code(force: Union[bool, str]) -> int:
    if force == "end":
        return 2
    return 1 if force else 0


class HTML2Text(html.parser.HTMLParser):
    def __init__(
        self,
        out: Optional[OutCallback] = None,
        baseurl: str = "",
        bodywidth: int = config.BODY_WIDTH,
    ) -> None:
        super().__init__(convert_charrefs=False)
        config.UNIFIABLE["nbsp"] = _settings.NBSP_PLACEHOLDER
        self.__dict__.update(_settings.defaults())
        self.body_width = bodywidth
        self.baseurl = baseurl
        self.tag_callback: Any = None
        self.outtextlist: List[str] = []
        self._own_out: Optional[OutCallback] = self.outtextf if out is None else None
        self.out: OutCallback = self._own_out if out is None else out
        self._scribal_ops: Optional[List[Tuple[Any, ...]]] = None
        self._core = _scribal.Core(_read_settings(self), _parser.REVISION)


    def _hook(self) -> Tuple[Any, Any]:
        callback = self.tag_callback
        return (self, callback) if callback is not None else (None, None)

    def _piece_mode(self) -> bool:
        piece_mode = self.out is not self._own_out
        self._core.record_pieces(piece_mode)
        return piece_mode

    def _deliver(self, pieces: List[str]) -> None:
        for piece in pieces:
            self.out(piece)

    def _after(self, piece_mode: bool) -> None:
        if piece_mode:
            self._deliver(self._core.take_pieces())

    def reset(self) -> None:
        super().reset()
        core = self.__dict__.get("_core")
        if core is not None:
            core.reset_parser()

    def feed(self, data: str) -> None:
        if type(data) is not str:
            data = data.replace(_SCRIPT_SPLIT, "</ignore>")
        piece_mode = self._piece_mode()
        self._core.feed(data, _read_settings(self), *self._hook())
        self._after(piece_mode)

    def close(self) -> None:
        piece_mode = self._piece_mode()
        self._core.close(_read_settings(self), *self._hook())
        self._after(piece_mode)

    def finish(self) -> str:
        if not self._piece_mode():
            return self._core.finish(_read_settings(self), *self._hook())
        self._deliver(self._core.finish_pieces(_read_settings(self), *self._hook()))
        text = "".join(self.outtextlist)
        self.outtextlist = []
        nbsp = "\xa0" if self.unicode_snob else " "
        return text.replace(_settings.NBSP_PLACEHOLDER, nbsp)

    def handle(self, data: str) -> str:
        if type(data) is not str:
            data = data.replace(_SCRIPT_SPLIT, "</ignore>")
        if not self._piece_mode():
            return self._core.handle(data, _read_settings(self), *self._hook())
        self.feed(data)
        self.feed("")
        return self._core.postprocess(self.finish(), _read_settings(self))

    @property
    def abbr_title(self) -> Optional[str]:
        return self._core.state()[0]

    @property
    def abbr_data(self) -> Optional[str]:
        return self._core.state()[1]

    @property
    def abbr_list(self) -> Dict[str, str]:
        return dict(self._core.state()[2])

    @property
    def acount(self) -> int:
        return self._core.state()[3]

    @property
    def outcount(self) -> int:
        return self._core.state()[4]

    def outtextf(self, s: str) -> None:
        self.outtextlist.append(s)

    def optwrap(self, text: str) -> str:
        return _scribal.optwrap(
            text,
            self.body_width,
            self.wrap_links,
            self.wrap_list_items,
            self.wrap_tables,
            self.backquote_code_style,
            self.ul_item_mark,
        )

    def o(self, data: str, puredata: bool = False, force: Union[bool, str] = False) -> None:
        if self._scribal_ops is not None:
            self._scribal_ops.append(("o", data, bool(puredata), _force_code(force)))
            return
        piece_mode = self._piece_mode()
        self._core.o(_read_settings(self), data, bool(puredata), _force_code(force))
        self._after(piece_mode)

    def _break(self, kind: str) -> None:
        if self._scribal_ops is not None:
            self._scribal_ops.append((kind,))
            return
        self._core.brk(_read_settings(self), kind)

    def p(self) -> None:
        self._break("p")

    def pbr(self) -> None:
        self._break("pbr")

    def soft_br(self) -> None:
        self._break("soft_br")

    def handle_tag(self, tag: str, attrs: Dict[str, Optional[str]], start: bool) -> None:
        piece_mode = self._piece_mode()
        self._core.tag_event(_read_settings(self), tag, attrs, start, *self._hook())
        self._after(piece_mode)

    def handle_starttag(self, tag: str, attrs: List[Tuple[str, Optional[str]]]) -> None:
        self.handle_tag(tag, dict(attrs), True)

    def handle_endtag(self, tag: str) -> None:
        self.handle_tag(tag, {}, False)

    def handle_data(self, data: str, entity_char: bool = False) -> None:
        piece_mode = self._piece_mode()
        self._core.data_event(_read_settings(self), data, entity_char)
        self._after(piece_mode)

    def handle_charref(self, c: str) -> None:
        piece_mode = self._piece_mode()
        self._core.charref_event(_read_settings(self), c)
        self._after(piece_mode)

    def handle_entityref(self, c: str) -> None:
        piece_mode = self._piece_mode()
        self._core.entityref_event(_read_settings(self), c)
        self._after(piece_mode)

    def charref(self, name: str) -> str:
        return _scribal.charref(name, self.unicode_snob, *_settings.int_limit())

    def entityref(self, c: str) -> str:
        return _scribal.entityref(c, self.unicode_snob, _settings.changed_unifiable())

    def google_nest_count(self, style: Dict[str, str]) -> int:
        limit = _settings.int_limit()
        return int(_scribal.google_nest_count(style, self.google_list_indent, *limit))
