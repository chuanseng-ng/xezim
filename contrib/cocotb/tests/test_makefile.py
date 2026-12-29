"""Tests for Makefile.xezim, install_makefile.py and preload/sitecustomize.py.

Needs cocotb 2.0 or 2.1, pytest, GNU make and an xezim build. From the
repository root, after `cargo build --release`:

    XEZIM_BIN=$PWD/target/release/xezim python -m pytest contrib/cocotb/tests
"""

import os
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

HERE = Path(__file__).resolve().parent
CONTRIB = HERE.parent
INSTALL = CONTRIB / "install_makefile.py"


def preload_env(**extra):
    env = dict(os.environ)
    path = [str(CONTRIB / "preload"), str(CONTRIB)]
    if env.get("PYTHONPATH"):
        path.append(env["PYTHONPATH"])
    env["PYTHONPATH"] = os.pathsep.join(path)
    env.update(extra)
    return env


def test_install_writes_a_stub_and_removes_it(tmp_path):
    subprocess.run([sys.executable, INSTALL, "--dest", tmp_path], check=True)
    stub = (tmp_path / "Makefile.xezim").read_text()
    assert f"include {CONTRIB / 'Makefile.xezim'}" in stub
    subprocess.run([sys.executable, INSTALL, "--dest", tmp_path, "--remove"], check=True)
    assert not (tmp_path / "Makefile.xezim").exists()


def test_install_leaves_a_foreign_makefile_alone(tmp_path):
    (tmp_path / "Makefile.xezim").write_text("# someone else's\n")
    r = subprocess.run([sys.executable, INSTALL, "--dest", tmp_path], capture_output=True)
    assert r.returncode == 1
    assert (tmp_path / "Makefile.xezim").read_text() == "# someone else's\n"


def test_preload_registers_the_runner_without_an_import():
    # Any existing file stands in for the binary: get_runner only checks it.
    code = "import cocotb_tools.runner as r; print(type(r.get_runner('xezim')).__name__)"
    r = subprocess.run(
        [sys.executable, "-c", code],
        env=preload_env(XEZIM_BIN=sys.executable),
        capture_output=True,
        text=True,
        check=True,
    )
    assert r.stdout.strip() == "Xezim"


def test_preload_does_not_load_cocotb_config_early():
    # Importing xezim_runner at startup would make this warn that
    # cocotb_tools.config is already in sys.modules.
    subprocess.run(
        [sys.executable, "-W", "error::RuntimeWarning", "-m", "cocotb_tools.config", "--lib-dir"],
        env=preload_env(),
        capture_output=True,
        check=True,
    )


DUT = """\
module mk_dut(output logic [7:0] q);
  assign q = 8'd42;
endmodule
"""

TEST = """\
import cocotb
from cocotb.triggers import Timer


@cocotb.test()
async def reads_q(dut):
    await Timer(1, "ns")
    assert int(dut.q.value) == 42
"""

MAKEFILE = """\
SIM ?= xezim
TOPLEVEL_LANG ?= verilog
VERILOG_SOURCES = $(PWD)/mk_dut.sv
COCOTB_TOPLEVEL = mk_dut
COCOTB_TEST_MODULES = test_mk
include $(shell cocotb-config --makefiles)/Makefile.sim
"""


@pytest.mark.skipif(shutil.which("make") is None, reason="needs GNU make")
def test_make_flow_runs_a_test(tmp_path):
    xezim = os.environ.get("XEZIM_BIN", "xezim")
    if shutil.which(xezim) is None and not Path(xezim).is_file():
        pytest.skip("needs an xezim build in XEZIM_BIN or on PATH")
    # A private copy of cocotb's makefiles, so the test installs nothing into
    # the environment; COCOTB_MAKEFILES_DIR on the command line points at it.
    makefiles = tmp_path / "makefiles"
    cfg = subprocess.run(
        [sys.executable, "-m", "cocotb_tools.config", "--makefiles"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout.strip()
    shutil.copytree(cfg, makefiles)
    (makefiles / "simulators" / "Makefile.xezim").unlink(missing_ok=True)
    subprocess.run([sys.executable, INSTALL, "--dest", makefiles / "simulators"], check=True)

    work = tmp_path / "work"
    work.mkdir()
    (work / "mk_dut.sv").write_text(DUT)
    (work / "test_mk.py").write_text(TEST)
    (work / "Makefile").write_text(MAKEFILE)
    env = dict(os.environ, XEZIM_BIN=xezim, PWD=str(work))
    env["PATH"] = os.pathsep.join([str(Path(sys.executable).parent), env.get("PATH", "")])
    r = subprocess.run(
        ["make", f"COCOTB_MAKEFILES_DIR={makefiles}"],
        cwd=work,
        env=env,
        capture_output=True,
        text=True,
    )
    log = r.stdout + r.stderr
    assert r.returncode == 0, log
    from cocotb_tools.check_results import get_results

    assert get_results(work / "results.xml") == (1, 0), log
