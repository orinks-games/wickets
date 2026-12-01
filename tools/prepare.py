#!/usr/bin/env python3
"""Get the private overlay ready before `hearken play` or `hearken release`.

Hearken runs this before every build (`prepare` in crates/wickets/Cargo.toml),
so checking out a pull request in either repository and running
`hearken play` is all it takes. It:

1. Pairs the overlay (secrets/) with the public checkout, so the two always
   build together (see `decide`, the state machine below).
2. Copies the overlay's sounds in (tools/overlay.py).
3. Pins the full build when the overlay is here (WICKETS_MODE=full), so a
   missing piece fails loudly instead of building the public game.

Pairing, in order:

- No secrets folder: the public build. Nothing else to do.
- In CI (CI is set), or either checkout is not git: the overlay is used as
  checked out. CI picks its own pair.
- The secrets folder has uncommitted changes: it stays as it is.
- The secrets folder was switched to a branch other than main after the
  public checkout last changed branch (a secrets pull request): it leads.
  It is brought up to date, and when the public repository has a branch of
  the same name, the public checkout switches to it (if it has no changes
  of its own).
- Otherwise the public checkout leads:
  - a branch with a same-named secrets branch (a paired pull request)
    takes that branch, up to date;
  - otherwise (main, or a public-only pull request) the secrets main of
    the day the public checkout last took in main: the latest main when
    the checkout has every main commit, else secrets main as it was just
    before the next public main commit it lacks. So an older branch gets
    the overlay it was written against, not one that needs newer engine
    code.

Network trouble is never fatal: it pairs with what was fetched before.
Prints one short line per thing it did. `--dry-run` says what it would do.
"""

from __future__ import annotations

import argparse
import os
import subprocess
import sys
from dataclasses import dataclass
from enum import Enum
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SECRETS = ROOT / "secrets"
MAIN = "main"
# Where the overlay's last automatic pick is kept, in its git folder.
PICK_FILE = "hearken-pair"


# --- git -------------------------------------------------------------------


class Repo:
    def __init__(self, path: Path) -> None:
        self.path = path

    def run(self, *args: str, timeout: float = 120) -> subprocess.CompletedProcess:
        return subprocess.run(
            ["git", *args],
            cwd=self.path,
            capture_output=True,
            text=True,
            timeout=timeout,
            env={**os.environ, "GIT_TERMINAL_PROMPT": "0"},
        )

    def out(self, *args: str) -> str | None:
        try:
            done = self.run(*args)
        except (OSError, subprocess.TimeoutExpired):
            return None
        return done.stdout.strip() if done.returncode == 0 else None

    def ok(self, *args: str, timeout: float = 120) -> bool:
        try:
            return self.run(*args, timeout=timeout).returncode == 0
        except (OSError, subprocess.TimeoutExpired):
            return False

    def is_repo(self) -> bool:
        return self.out("rev-parse", "--is-inside-work-tree") == "true"

    def head(self) -> str | None:
        return self.out("rev-parse", "HEAD")

    def branch(self) -> str | None:
        """The checked-out branch, or None on a detached HEAD."""
        return self.out("symbolic-ref", "--quiet", "--short", "HEAD")

    def dirty(self) -> bool:
        """Changes to tracked files (untracked files never block a switch
        here: the overlay's copied sounds are untracked)."""
        status = self.out("status", "--porcelain", "--untracked-files=no")
        return bool(status)

    def sha(self, ref: str) -> str | None:
        return self.out("rev-parse", "--verify", "--quiet", f"{ref}^{{commit}}")

    def last_switch(self) -> int:
        """When HEAD last changed branch or commit by a checkout (unix
        time), 0 if never."""
        log = self.out("reflog", "-n", "200", "--date=unix", "--format=%gd %gs")
        for line in (log or "").splitlines():
            stamp, _, subject = line.partition(" ")
            if subject.startswith("checkout:"):
                try:
                    return int(stamp.split("{", 1)[1].rstrip("}"))
                except (IndexError, ValueError):
                    return 0
        return 0

    def git_path(self, name: str) -> Path:
        found = self.out("rev-parse", "--git-path", name) or f".git/{name}"
        path = Path(found)
        return path if path.is_absolute() else self.path / path


# --- the decision (pure: the state machine) ---------------------------------


class Lead(Enum):
    """Which checkout says what to build."""

    NO_OVERLAY = "no secrets folder"
    AS_IS = "overlay used as checked out"
    OVERLAY_EDITED = "overlay has changes of its own"
    OVERLAY = "overlay leads"
    PUBLIC = "public checkout leads"


@dataclass(frozen=True)
class Facts:
    """What `decide` needs to know, gathered by `gather`."""

    overlay: bool
    ci: bool
    both_git: bool
    overlay_dirty: bool
    overlay_branch: str | None
    overlay_head: str | None
    overlay_switched: int
    public_switched: int
    last_pick: str | None


def decide(f: Facts) -> Lead:
    if not f.overlay:
        return Lead.NO_OVERLAY
    if f.ci or not f.both_git:
        return Lead.AS_IS
    if f.overlay_dirty:
        return Lead.OVERLAY_EDITED
    chosen_by_hand = (
        f.overlay_branch not in (None, MAIN)
        and f.overlay_head != f.last_pick
        and f.overlay_switched > f.public_switched
    )
    return Lead.OVERLAY if chosen_by_hand else Lead.PUBLIC


@dataclass(frozen=True)
class Pick:
    """The overlay commit to build: a branch to be on (up to date with
    origin), or a commit of main to rest on (detached)."""

    branch: str | None
    commit: str
    why: str


# --- doing it ---------------------------------------------------------------


def say(line: str) -> None:
    print(line, flush=True)


def gather(public: Repo, overlay: Repo) -> Facts:
    present = (SECRETS / "WICKETS_SECRETS").is_file()
    both = present and public.is_repo() and overlay.is_repo()
    pick_file = overlay.git_path(PICK_FILE) if both else None
    last = None
    if pick_file and pick_file.is_file():
        last = pick_file.read_text(encoding="utf-8").strip() or None
    return Facts(
        overlay=present,
        ci=bool(os.environ.get("CI")),
        both_git=both,
        overlay_dirty=both and overlay.dirty(),
        overlay_branch=overlay.branch() if both else None,
        overlay_head=overlay.head() if both else None,
        overlay_switched=overlay.last_switch() if both else 0,
        public_switched=public.last_switch() if both else 0,
        last_pick=last,
    )


def fetch(repo: Repo, *refspecs: str) -> bool:
    return repo.ok("fetch", "--quiet", "--prune", "origin", *refspecs, timeout=180)


def public_branch_on_origin(public: Repo, name: str) -> bool:
    """Whether the public repository has branch `name` (fetched to
    origin/name if so)."""
    return fetch(public, f"+refs/heads/{name}:refs/remotes/origin/{name}") and bool(
        public.sha(f"origin/{name}")
    )


def pick_for_public(public: Repo, overlay: Repo) -> Pick | None:
    """The overlay commit that goes with the public checkout."""
    branch = public.branch()
    if branch and branch != MAIN:
        twin = overlay.sha(f"origin/{branch}")
        if twin:
            return Pick(branch, twin, f"its branch {branch}, to match")
    tip = overlay.sha(f"origin/{MAIN}")
    public_main = public.sha(f"origin/{MAIN}")
    if not tip:
        return None
    if not public_main:
        return Pick(MAIN, tip, "main")
    base = public.out("merge-base", "HEAD", f"origin/{MAIN}")
    if not base or base == public_main:
        return Pick(MAIN, tip, "main")
    # The first public main commit this checkout lacks, and when it landed.
    missing = public.out(
        "rev-list", "--first-parent", "--reverse", f"{base}..origin/{MAIN}"
    )
    first = (missing or "").splitlines()[:1]
    when = public.out("show", "-s", "--format=%ct", first[0]) if first else None
    if not when:
        return Pick(MAIN, tip, "main")
    older = overlay.out(
        "rev-list", "-1", "--first-parent", f"--before={int(when) - 1}", f"origin/{MAIN}"
    )
    if not older or older == tip:
        return Pick(MAIN, tip, "main")
    day = overlay.out("show", "-s", "--format=%cd", "--date=format:%b %d", older)
    return Pick(None, older, f"main from {day or older[:8]}, to match this older code")


def move_overlay(overlay: Repo, pick: Pick) -> bool:
    """Put the overlay on `pick`. False when git refuses."""
    if pick.branch:
        if overlay.branch() != pick.branch:
            have_local = overlay.sha(f"refs/heads/{pick.branch}")
            args = (
                ["checkout", "--quiet", pick.branch]
                if have_local
                else ["checkout", "--quiet", "-b", pick.branch, "--track", f"origin/{pick.branch}"]
            )
            if not overlay.ok(*args):
                return False
        if overlay.head() != pick.commit and not overlay.ok(
            "merge", "--quiet", "--ff-only", pick.commit
        ):
            return False
    elif not overlay.ok("checkout", "--quiet", "--detach", pick.commit):
        return False
    return True


def follow_overlay(public: Repo, overlay: Repo, dry: bool) -> None:
    """A secrets pull request was checked out by hand: bring it up to date,
    and put the public checkout on the same-named branch when there is one."""
    branch = overlay.branch() or ""
    if fetch(overlay) and not dry:
        upstream = overlay.sha(f"origin/{branch}")
        if upstream and overlay.head() != upstream:
            overlay.ok("merge", "--quiet", "--ff-only", upstream)
    if public.branch() == branch:
        say(f"Secrets: on {branch}, the same branch as here.")
        return
    if dry:
        say(f"Would check for a public branch {branch} and switch to it.")
        return
    if not public_branch_on_origin(public, branch):
        say(f"Secrets: on {branch}, with this checkout as it is.")
        return
    if public.dirty():
        say(f"Secrets is on {branch}. This checkout has changes, so it stays put.")
        return
    local = public.sha(f"refs/heads/{branch}")
    args = (
        ["checkout", "--quiet", branch]
        if local
        else ["checkout", "--quiet", "-b", branch, "--track", f"origin/{branch}"]
    )
    if public.ok(*args):
        public.ok("merge", "--quiet", "--ff-only", f"origin/{branch}")
        say(f"Secrets is on {branch}, so this checkout switched to it too.")
    else:
        say(f"Secrets is on {branch}. Could not switch this checkout to match.")


def follow_public(public: Repo, overlay: Repo, dry: bool) -> None:
    # Fetching only updates origin/ refs, so a dry run fetches too.
    online = fetch(overlay) and fetch(public, f"+refs/heads/{MAIN}:refs/remotes/origin/{MAIN}")
    pick = pick_for_public(public, overlay)
    if pick is None:
        say("Secrets: no main branch found, so it stays as it is.")
        return
    offline = "" if online else " (offline, from the last fetch)"
    if overlay.head() == pick.commit and (pick.branch is None or overlay.branch() == pick.branch):
        if dry:
            say(f"Secrets: already on {pick.why}.")
        return
    if dry:
        say(f"Would put secrets on {pick.why}{offline}.")
        return
    if not move_overlay(overlay, pick):
        say(f"Secrets: could not switch to {pick.why}. Building it as it is.")
        return
    overlay.git_path(PICK_FILE).write_text(pick.commit + "\n", encoding="utf-8")
    say(f"Secrets: {pick.why}{offline}.")


def overlay_sounds(clean: bool) -> None:
    args = [sys.executable, str(ROOT / "tools" / "overlay.py")]
    if clean:
        args.append("--clean")
    subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("command", nargs="?", default="play", help="play or release")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    public, overlay = Repo(ROOT), Repo(SECRETS)
    facts = gather(public, overlay)
    lead = decide(facts)

    if lead is Lead.NO_OVERLAY:
        say("No secrets folder, so this is the public build.")
        return 0
    if lead is Lead.OVERLAY_EDITED:
        say("Secrets has changes of its own, so it is built as it is.")
    if not args.dry_run:
        # The old pick's sounds go before the overlay moves, so none are
        # left behind from another branch.
        overlay_sounds(clean=True)
    if lead is Lead.OVERLAY:
        follow_overlay(public, overlay, args.dry_run)
    elif lead is Lead.PUBLIC:
        follow_public(public, overlay, args.dry_run)
    if not args.dry_run:
        overlay_sounds(clean=False)
    if not os.environ.get("WICKETS_MODE"):
        print("hearken:env=WICKETS_MODE=full")
    return 0


if __name__ == "__main__":
    sys.exit(main())
