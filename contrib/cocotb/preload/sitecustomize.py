"""Make ``cocotb_tools.runner.get_runner("xezim")`` work without an import.

A test module or harness that calls ``get_runner(os.environ["SIM"])`` itself
only finds the xezim backend once ``xezim_runner`` has been imported. With
this directory and ``contrib/cocotb`` on ``PYTHONPATH`` (Makefile.xezim adds
both), ``xezim_runner`` is imported right after ``cocotb_tools.runner``
finishes loading, and not before. Importing it eagerly here would load
``cocotb_tools.config`` first, and a later ``python -m cocotb_tools.config``
would warn that the module is already in ``sys.modules``.

Python imports only the first ``sitecustomize`` on ``sys.path``. This one
runs the next one it finds, so an environment's own ``sitecustomize`` still
takes effect.
"""

import importlib.abc
import importlib.util
import os
import sys

_TARGET = "cocotb_tools.runner"


class _RegisterXezim(importlib.abc.MetaPathFinder):
    def find_spec(self, name, path=None, target=None):
        if name != _TARGET:
            return None
        sys.meta_path.remove(self)
        spec = importlib.util.find_spec(name)
        if spec is None or spec.loader is None:
            return spec
        exec_module = spec.loader.exec_module

        def exec_then_register(module):
            exec_module(module)
            try:
                import xezim_runner  # noqa: F401  registers "xezim"
            except ImportError:
                pass

        spec.loader.exec_module = exec_then_register
        return spec


if _TARGET not in sys.modules:
    sys.meta_path.insert(0, _RegisterXezim())


def _chain_next_sitecustomize():
    here = os.path.dirname(os.path.abspath(__file__))
    for entry in sys.path:
        if os.path.abspath(entry or os.curdir) == here:
            continue
        candidate = os.path.join(entry, "sitecustomize.py")
        if os.path.isfile(candidate):
            spec = importlib.util.spec_from_file_location("_xezim_next_sitecustomize", candidate)
            if spec and spec.loader:
                spec.loader.exec_module(importlib.util.module_from_spec(spec))
            return


_chain_next_sitecustomize()
