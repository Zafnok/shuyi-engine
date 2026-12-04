"""Tests of `check.py`'s server (ticket 3598). Needs Playwright, as `check.py` does.

Run from the repository's root, in the checker's venv:

    python -m unittest discover -s tools/web-check -p "test_*.py"
"""

from __future__ import annotations

import unittest
from pathlib import Path

from check import JS_TESTS, SHELL, JsTestsHandler


def served(path: str) -> Path:
    """The file `JsTestsHandler` serves at `path`, with `SHELL` at the root."""
    handler = JsTestsHandler.__new__(JsTestsHandler)
    handler.directory = str(SHELL)
    return Path(handler.translate_path(path)).resolve()


def inside(path: Path, folder: Path) -> bool:
    return path == folder.resolve() or folder.resolve() in path.parents


class JsTestsPaths(unittest.TestCase):
    def test_the_page_and_the_shell(self) -> None:
        self.assertEqual(served("/js-tests/index.html"), (JS_TESTS / "index.html").resolve())
        self.assertEqual(served("/js-tests/index.html?a=1#b"), (JS_TESTS / "index.html").resolve())
        self.assertEqual(served("/js-tests/"), JS_TESTS.resolve())
        self.assertEqual(served("/net.js"), (SHELL / "net.js").resolve())

    def test_no_request_leaves_its_folder(self) -> None:
        for path in [
            "/js-tests/../../../Cargo.toml",
            "/js-tests/%2e%2e/%2e%2e/%2e%2e/Cargo.toml",
            "/js-tests/..%2f..%2f..%2fCargo.toml",
            "/js-tests//etc/passwd",
            "/js-tests/C:/Windows/win.ini",
        ]:
            with self.subTest(path=path):
                self.assertTrue(inside(served(path), JS_TESTS), served(path))
        for path in ["/../../../Cargo.toml", "/%2e%2e/%2e%2e/Cargo.toml"]:
            with self.subTest(path=path):
                self.assertTrue(inside(served(path), SHELL), served(path))


if __name__ == "__main__":
    unittest.main()
