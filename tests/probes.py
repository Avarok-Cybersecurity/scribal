"""Documents on which CPython's html.parser revisions disagree (see docs/COMPAT.md): compared
with the oracle by the differential tests, and recorded per revision for the Rust tests by
scripts/record-revision-probes.py."""

PROBES = [
    "&#12abc", "x &#x1F600", "&#12", "a &abc", "a &amp", "&#x", "&#xg z", "<![foo bar]>",
    "<![if x]>y", "a<!--b", "<title>a&amp;b</title>c", "<plaintext><b>x", "<xmp><b>x</b></xmp>y",
    "<a href='x&ampy=1'>t</a>", "&#99999999999999", "<a href=\"x\",b>t</a>", "<a href=x ,b>t</a>",
    "<!-->x-->y", "<!--->x-->y", "a<!--x--!>b", "a<!--x--!b-->c", "<a b= 'x>y", "<a b='x>y",
    "<a b ='x>y", "<a b==c>t</a>", "x</", "x</a", "x<a", "x<!", "x<?p", "x<![CDATA[y",
    "<![CDATA[a]]>b", "<![CDATA[a] ]>b]]>c", "<script>a</script x>b", "<script>a</scriptx>b",
    "<SCRIPT>a</sCrIpT >b", "<textarea>a&amp;<b>c</textarea>d", "<title>x &copy y</title>z",
    "<iframe><b>x</b></iframe>y", "<noembed>a</noembed>", "a\x00b<a\x00b>c</a\x00b>",
    "<a\tb=c\x0bd>x</a>", "<p\u00a0class=x>y</p>", "<a href='&notit;'>x</a>",
    "<a href='&amp=1'>x</a>", "<a href='&#65='>x</a>", "</ a>x", "</>x", "</1>x", "<!DOCTYPE",
    "&#", "&#x41", "&copy", "&#&#;<a", "<p>&#12a; rest <b>bold</b></p>", "<p>&#1a\u00a0\u200b rest</p>",
]
