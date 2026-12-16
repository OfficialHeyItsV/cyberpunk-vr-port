"""Check the compiled r141 death hooks in a redscript-cli bytecode dump."""
import argparse
import re
from pathlib import Path


NPC = "NPCPuppet"
TASK = "AIDeathReactionsTask"
THROES = "ChromeRagdoll.CRDeathThroes"
BLEND = "ChromeRagdoll.CRDeathBlend"
CLAIM = "RagdollPhysicsOverhaul.RPO_ShouldForceRagdollDeath"
SKIP = "ShouldSkipDeathAnimation"
RESTORE = "OnRPORestoreCorpsePose"


def read_calls(path):
    """Keep call order. Generated wrapper numbers change across compilations."""
    classes = {}
    cls = fn = None
    with path.open(encoding="utf-8-sig") as dump:
        for line in dump:
            if line.startswith("}"):
                cls = fn = None
            elif "class " in line and not line.startswith(" "):
                match = re.search(r"\bclass ([\w.]+)", line)
                cls = match[1] if match else None
                if cls not in (NPC, TASK, "ScriptedPuppet", THROES, BLEND):
                    cls = None
                else:
                    classes[cls] = {}
                fn = None
            elif cls and "func " in line:
                match = re.search(r"\bfunc ([^ (]+)\(", line)
                if match:
                    fn = match[1]
                    classes[cls][fn] = []
            elif fn and "invoke" in line and " // " in line:
                classes[cls][fn].append(line.split(" // ", 1)[1].split(";")[0].strip())
    return classes


def wrappers(methods, name):
    seen = set()
    while name:
        assert name not in seen, f"cycle in {name}"
        seen.add(name)
        calls = methods[name]
        yield calls
        targets = {c for c in calls if c.startswith("wrapper$")}
        assert len(targets) <= 1, f"ambiguous chain in {name}"
        name = next(iter(targets), None)


def verify(graph, rpo, chrome):
    # r140 wrapped both of these. The original game task must now be reachable directly.
    ai = graph[TASK]
    assert "ShouldUseRagdoll" in ai["GetDeathReactionType"]
    assert "GetMappingValue" in ai["ShouldFastForward"]
    assert any(CLAIM in row for row in wrappers(ai, "ShouldUseRagdoll")) == rpo

    npc = graph[NPC]
    assert (RESTORE in npc) == rpo
    if rpo:
        restore = list(wrappers(npc, RESTORE))[-1]
        assert restore.index("IsRagdolling") < restore.index("GetSimTime") < restore.index("DelayEvent")
        assert any(c.startswith("proxy$") for c in restore)
        assert "CreateForceRagdollEvent" not in restore

    death = list(wrappers(npc, "OnDeath"))
    locks = [i for i, row in enumerate(death) if {"Prepare", "Start", "Schedule"} <= set(row)]
    guards = [i for i, row in enumerate(death) if CLAIM in row and "SplatCompatibility" in row]
    assert len(locks) == int(chrome)
    assert len(guards) == int(chrome and rpo)
    if chrome:
        assert SKIP in graph[THROES]["Eligible"]
        for method in ("Prepare", "Start"):
            calls = graph[THROES][method]
            assert calls.index("Eligible") < calls.index("SetDisableRagdoll")
        assert SKIP in graph[BLEND]["Schedule"]
    if chrome and rpo:
        assert guards[0] < locks[0], "the VR guard must run before Meat and Chrome"
        guard = death[guards[0]]
        assert {"IsRagdollCombatant", "HasSpecialDeathAnimation", "Release", "End"} <= set(guard)
        assert not {"SetDisableRagdoll", "DelayEvent", "CreateForceRagdollEvent"} & set(guard)
        skip = list(wrappers(graph["ScriptedPuppet"], SKIP))
        assert len(skip) >= 3 and CLAIM in skip[-1] and "OperatorLogicAnd" in skip[-2]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("dump", type=Path)
    parser.add_argument("--chrome", action="store_true")
    parser.add_argument("--rpo", action="store_true")
    args = parser.parse_args()
    verify(read_calls(args.dump), args.rpo, args.chrome)
    print("Death hook checks passed")
