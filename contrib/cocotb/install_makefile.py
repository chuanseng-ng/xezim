"""Install Makefile.xezim into the active cocotb, so ``make SIM=xezim`` works.

cocotb looks for ``Makefile.$(SIM)`` only in its own
``cocotb_tools/makefiles/simulators/`` directory. This writes a two-line stub
there that includes ``contrib/cocotb/Makefile.xezim`` from this checkout, so
updating the checkout updates the makefile. Run it with the Python that has
cocotb installed::

    python contrib/cocotb/install_makefile.py            # install
    python contrib/cocotb/install_makefile.py --remove   # uninstall
    python contrib/cocotb/install_makefile.py --dest DIR # another directory
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
MARKER = "# Installed by xezim contrib/cocotb/install_makefile.py"


def simulators_dir() -> Path:
    out = subprocess.run(
        [sys.executable, "-m", "cocotb_tools.config", "--makefiles"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()
    return Path(out) / "simulators"


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--dest", type=Path, help="simulators directory to write to")
    ap.add_argument("--remove", action="store_true", help="remove the stub")
    args = ap.parse_args(argv)

    dest = (args.dest or simulators_dir()) / "Makefile.xezim"
    if dest.exists() and MARKER not in dest.read_text(errors="replace"):
        print(f"{dest} exists and was not written by this script; leaving it", file=sys.stderr)
        return 1
    if args.remove:
        dest.unlink(missing_ok=True)
        print(f"removed {dest}")
        return 0
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text(f"{MARKER}\ninclude {HERE / 'Makefile.xezim'}\n")
    print(f"wrote {dest}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
