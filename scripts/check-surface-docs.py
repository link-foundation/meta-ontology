"""Check the local links in the public guides for the deployable surfaces."""

import re
from pathlib import Path
from urllib.parse import unquote, urlsplit

guides = [
    Path("README.md"),
    Path("js/README.md"),
    Path("docs/plan/05-microservice.md"),
    Path("docs/plan/06-web-app.md"),
    Path("docs/case-studies/issue-21/README.md"),
]

missing = []
for guide in guides:
    text = guide.read_text(encoding="utf-8")
    if len(text.splitlines()) > 2500 or not text.startswith("# "):
        raise SystemExit(f"{guide}: expected a title and at most 2500 lines")
    source = re.sub(r"(?ms)^(`{3,}|~{3,})[^\n]*\n.*?^\1\s*$", "", text)
    for link in re.findall(r"!?\[[^\]\n]*\]\(([^ )]+)\)", source):
        url = urlsplit(link)
        if url.scheme or url.netloc or not url.path:
            continue
        target = guide.parent / unquote(url.path)
        if not target.exists():
            missing.append(f"{guide}: missing link target {link}")

if missing:
    raise SystemExit("\n".join(missing))
