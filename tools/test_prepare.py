"""Tests for prepare.py: python3 -m unittest discover -s tools.

Each test builds a small public repository and overlay, each with an
origin, and runs prepare.py in the public checkout as `hearken play` would.
"""

import os
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parent


class Lab:
    """Two origins and their checkouts: public/ with secrets/ inside."""

    def __init__(self, root: Path) -> None:
        self.root = root
        self.clock = 1_790_000_000
        self.public = root / "public"
        self.secrets = self.public / "secrets"
        for name, marker in (("public-origin", None), ("secrets-origin", "WICKETS_SECRETS")):
            seed = root / f"{name}-seed"
            seed.mkdir()
            self.git(seed, "init", "-q", "-b", "main")
            (seed / "file.txt").write_text("0\n")
            if marker:
                (seed / marker).write_text("")
                (seed / "sounds").mkdir()
                (seed / "sounds" / "private.ogg").write_text("ogg")
            else:
                (seed / "tools").mkdir()
                shutil.copy(TOOLS / "prepare.py", seed / "tools")
                shutil.copy(TOOLS / "overlay.py", seed / "tools")
                (seed / "sounds").mkdir()
                (seed / ".gitignore").write_text("/secrets/\n")
            self.git(seed, "add", "-A")
            self.commit(seed, "start")
            self.git(root, "clone", "-q", "--bare", str(seed), str(root / f"{name}.git"))
        self.git(root, "clone", "-q", str(root / "public-origin.git"), str(self.public))
        self.git(root, "clone", "-q", str(root / "secrets-origin.git"), str(self.secrets))

    def env(self) -> dict:
        env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        env.pop("CI", None)
        env.pop("WICKETS_MODE", None)
        env.update(
            GIT_AUTHOR_NAME="t",
            GIT_AUTHOR_EMAIL="t@t",
            GIT_COMMITTER_NAME="t",
            GIT_COMMITTER_EMAIL="t@t",
        )
        return env

    def git(self, where: Path, *args: str, date: int | None = None) -> str:
        env = self.env()
        if date is not None:
            env["GIT_COMMITTER_DATE"] = env["GIT_AUTHOR_DATE"] = f"@{date} +0000"
        done = subprocess.run(
            ["git", *args], cwd=where, env=env, capture_output=True, text=True, check=True
        )
        return done.stdout.strip()

    def commit(self, where: Path, message: str) -> str:
        """A commit an hour after the last one, so dates order them."""
        self.clock += 3600
        (where / "file.txt").write_text(f"{message}\n")
        self.git(where, "add", "-A", date=self.clock)
        self.git(where, "commit", "-q", "-m", message, date=self.clock)
        return self.git(where, "rev-parse", "HEAD")

    def push_commit(self, origin: str, branch: str, message: str) -> str:
        """A commit on `branch` of an origin, made in a scratch clone."""
        work = self.root / f"work-{origin}-{time.monotonic_ns()}"
        self.git(self.root, "clone", "-q", str(self.root / f"{origin}.git"), str(work))
        if branch != "main":
            have = self.git(work, "ls-remote", "--heads", "origin", branch)
            self.git(work, "checkout", "-q", *(["-b", branch, f"origin/{branch}"] if have else ["-b", branch]))
        sha = self.commit(work, message)
        self.git(work, "push", "-q", "origin", f"HEAD:{branch}")
        return sha

    def checkout(self, where: Path, *args: str) -> None:
        # Reflog times are whole seconds: a later switch must be later.
        time.sleep(1.1)
        self.git(where, "fetch", "-q", "origin")
        self.git(where, "checkout", "-q", *args)

    def prepare(self, *extra: str, env: dict | None = None) -> str:
        done = subprocess.run(
            [sys.executable, str(self.public / "tools" / "prepare.py"), "play", *extra],
            cwd=self.public,
            env=env or self.env(),
            capture_output=True,
            text=True,
            check=True,
        )
        return done.stdout

    def head(self, where: Path) -> str:
        return self.git(where, "rev-parse", "HEAD")

    def branch(self, where: Path) -> str:
        return self.git(where, "rev-parse", "--abbrev-ref", "HEAD")


class Prepare(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.lab = Lab(Path(self.tmp.name))

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def test_no_overlay_is_the_public_build(self):
        shutil.rmtree(self.lab.secrets)
        out = self.lab.prepare()
        self.assertIn("public build", out)
        self.assertNotIn("WICKETS_MODE", out)

    def test_the_full_build_is_pinned_and_sounds_copied(self):
        out = self.lab.prepare()
        self.assertIn("hearken:env=WICKETS_MODE=full", out)
        self.assertTrue((self.lab.public / "sounds" / "private.ogg").is_file())
        env = self.lab.env()
        env["WICKETS_MODE"] = "stub"
        self.assertNotIn("WICKETS_MODE", self.lab.prepare(env=env))

    def test_a_paired_pull_request_takes_the_same_named_overlay_branch(self):
        lab = self.lab
        secret = lab.push_commit("secrets-origin", "feature", "secret side")
        lab.push_commit("public-origin", "feature", "public side")
        lab.checkout(lab.public, "feature")
        out = lab.prepare()
        self.assertIn("feature", out)
        self.assertEqual(lab.branch(lab.secrets), "feature")
        self.assertEqual(lab.head(lab.secrets), secret)
        # The overlay's branch moves on: the next play takes it.
        newer = lab.push_commit("secrets-origin", "feature", "secret fix")
        lab.prepare()
        self.assertEqual(lab.head(lab.secrets), newer)
        # Back to main: the overlay follows.
        lab.checkout(lab.public, "main")
        lab.prepare()
        self.assertEqual(lab.branch(lab.secrets), "main")

    def test_an_older_branch_gets_the_overlay_of_its_day(self):
        lab = self.lab
        old_secrets = lab.head(lab.secrets)
        lab.git(lab.public, "checkout", "-q", "-b", "old")  # from the first main
        lab.push_commit("public-origin", "main", "public moves on")
        newer = lab.push_commit("secrets-origin", "main", "needs the newer public main")
        lab.git(lab.secrets, "pull", "-q", "--ff-only")
        out = lab.prepare()
        self.assertIn("main from", out)
        self.assertEqual(lab.head(lab.secrets), old_secrets)
        # Up to date with main, it takes the newest overlay.
        lab.checkout(lab.public, "main")
        lab.git(lab.public, "merge", "-q", "--ff-only", "origin/main")
        lab.prepare()
        self.assertEqual(lab.head(lab.secrets), newer)
        self.assertEqual(lab.branch(lab.secrets), "main")

    def test_an_overlay_pull_request_checked_out_by_hand_is_kept(self):
        lab = self.lab
        only = lab.push_commit("secrets-origin", "secret-only", "secret only")
        lab.checkout(lab.secrets, "secret-only")
        out = lab.prepare()
        self.assertEqual(lab.head(lab.secrets), only)
        self.assertEqual(lab.branch(lab.public), "main")
        self.assertIn("secret-only", out)
        # Kept on later plays too.
        lab.prepare()
        self.assertEqual(lab.branch(lab.secrets), "secret-only")
        # Until the public checkout changes branch: then it leads.
        lab.checkout(lab.public, "-b", "other")
        lab.prepare()
        self.assertEqual(lab.branch(lab.secrets), "main")

    def test_an_overlay_pull_request_brings_its_public_twin(self):
        lab = self.lab
        lab.push_commit("secrets-origin", "paired", "secret side")
        public_side = lab.push_commit("public-origin", "paired", "public side")
        lab.checkout(lab.secrets, "paired")
        out = lab.prepare()
        self.assertIn("switched", out)
        self.assertEqual(lab.branch(lab.public), "paired")
        self.assertEqual(lab.head(lab.public), public_side)
        self.assertEqual(lab.branch(lab.secrets), "paired")

    def test_an_edited_overlay_is_left_alone(self):
        lab = self.lab
        lab.push_commit("secrets-origin", "feature", "secret side")
        lab.push_commit("public-origin", "feature", "public side")
        (lab.secrets / "file.txt").write_text("my edit\n")
        lab.checkout(lab.public, "feature")
        out = lab.prepare()
        self.assertIn("changes of its own", out)
        self.assertEqual(lab.branch(lab.secrets), "main")

    def test_ci_uses_the_overlay_as_checked_out(self):
        lab = self.lab
        lab.push_commit("secrets-origin", "feature", "secret side")
        lab.push_commit("public-origin", "feature", "public side")
        lab.checkout(lab.public, "feature")
        env = lab.env()
        env["CI"] = "true"
        out = lab.prepare(env=env)
        self.assertEqual(lab.branch(lab.secrets), "main")
        self.assertIn("hearken:env=WICKETS_MODE=full", out)

    def test_a_dry_run_changes_nothing(self):
        lab = self.lab
        lab.push_commit("secrets-origin", "feature", "secret side")
        lab.push_commit("public-origin", "feature", "public side")
        lab.checkout(lab.public, "feature")
        before = lab.head(lab.secrets)
        out = lab.prepare("--dry-run")
        self.assertIn("Would", out)
        self.assertEqual(lab.head(lab.secrets), before)


if __name__ == "__main__":
    unittest.main()
