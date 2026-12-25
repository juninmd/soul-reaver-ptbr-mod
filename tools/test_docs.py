import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CODE = re.compile(r"```.*?```", re.S)
LINK = re.compile(r"(?:\]\(|src=\"|href=\")([^)\"\s#]+)")


class DocsTests(unittest.TestCase):
    def test_every_relative_link_exists(self):
        pages = [*ROOT.glob("*.md"), *(ROOT / "docs").rglob("*.md")]
        broken = [
            f"{page.relative_to(ROOT)} -> {target}"
            for page in pages
            for target in LINK.findall(CODE.sub("", page.read_text(encoding="utf-8")))
            if not re.match(r"[a-z]+:", target) and not (page.parent / target).exists()
        ]
        self.assertEqual(broken, [])

    def test_every_guide_is_listed_in_the_readme(self):
        readme = (ROOT / "README.md").read_text(encoding="utf-8")
        missing = [page.name for page in (ROOT / "docs").glob("*.md") if f"docs/{page.name}" not in readme]
        self.assertEqual(missing, [])


if __name__ == "__main__":
    unittest.main()
