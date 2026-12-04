"""Build the offline Studio and Android Conway adapter from the exact gitlink."""
import argparse
from pathlib import Path
import subprocess

root = Path(__file__).resolve().parents[1]
source = root / "companions/automaton/upstream"
dest = root / "companions/native-studio/extension/conway-automaton.cjs"
revision = "d8f816881fd24b6f5e3d616e59edec387a447667"
parser = argparse.ArgumentParser()
parser.add_argument("--esbuild", default="esbuild", help="path to esbuild 0.27.3")
parser.add_argument("--check", action="store_true")
args = parser.parse_args()
if subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=source, text=True).strip() != revision:
    raise SystemExit("Initialize the pinned Conway submodule before building.")
if subprocess.check_output(["git", "status", "--porcelain", "--untracked-files=no"], cwd=source):
    raise SystemExit("The Conway source has local changes.")
if subprocess.check_output([args.esbuild, "--version"], text=True).strip() != "0.27.3":
    raise SystemExit("Use esbuild 0.27.3 to reproduce the adapter.")
exports = """
export {planGoal, validatePlannerOutput} from './src/orchestration/planner.ts';
export {parseSkillMd} from './src/skills/format.ts';
"""
code = subprocess.check_output(
    [args.esbuild, "--bundle", "--loader=ts", "--format=iife", "--global-name=ConwayAutomaton",
     "--target=es2020", "--log-level=warning"], input=exports, text=True, cwd=source)
license_text = (source / "LICENSE").read_text().strip()
content = f"/* Generated from Conway Automaton {revision} by scripts/build-automaton-adapter.py.\n{license_text}\n*/\n" + code + "\nif (typeof module === 'object') module.exports = ConwayAutomaton;\n"
if args.check:
    if dest.read_text() != content:
        raise SystemExit("Packaged Conway adapter differs from its pinned source.")
else:
    dest.write_text(content)
