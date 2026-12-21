"""Checks that do not need an installed game or GPU."""

import hashlib
import json
from pathlib import Path
import unittest

import reflections


class ReflectionTests(unittest.TestCase):
    def test_package_covers_each_permutation(self):
        root = Path(__file__).parent
        manifest = json.loads((root / 'runtime.json').read_bytes())
        group = root / 'core' / 'cyberpunkvrport' / 'shaders' / reflections.GROUP
        self.assertEqual({p.name for p in group.glob('*.dxil')}, set(reflections.INPUTS))
        for name, original in reflections.INPUTS.items():
            with self.subTest(name=name):
                path = group / name
                built = hashlib.sha256(path.read_bytes()).hexdigest()
                self.assertNotEqual(original, built)
                self.assertEqual(built, manifest[path.relative_to(root).as_posix()].lower())

    def test_rejects_unrecognized_shader(self):
        with self.assertRaises(ValueError):
            reflections.patch('define void @unknown() {}')

    def test_merge_preserves_confidence_and_both_composites(self):
        head = "  %sm.c = phi float [ %coverage, %left ], [ %other, %right ]\n"
        body = "".join(
            f"  %sm.{ch} = phi float [ %a{ch}, %left ], [ %b{ch}, %right ]\n"
            for ch in "rgb"
        )
        tail = "".join(
            f"  %{layer}.{c} = fmul fast float %sm.{c}, %sm.c\n"
            for layer in ("base", "coat") for c in "rgb"
        )
        result = reflections.patch(head + body + tail)
        self.assertTrue(result.startswith(head))
        self.assertTrue(result.endswith(tail))
        self.assertEqual(result.count(", %vr.keep\n"), 3)
        with self.assertRaises(ValueError):
            reflections.patch(result)
        with self.assertRaises(ValueError):
            reflections.patch(head + body + head + tail)

    def test_highlight_rolloff(self):
        # Read the actual shader constants so this fails on a sign or
        # exponent typo, even when a new container hash has been pinned.
        fixture = "".join(
            f"  %sm.{ch} = phi float [ %a, %left ], [ %b, %right ]\n" for ch in "rgb"
        ) + "  br label %next\n"
        ir = reflections.patch(fixture)

        def constant(name, operation):
            line = next(s for s in ir.splitlines() if s.startswith(f"  %vr.{name} = "))
            self.assertIn(operation, line)
            operands = line.split("float ")[1].split(", ")
            return float(next(op for op in operands if not op.startswith("%")))

        bias = constant("delta", "fadd fast float %vr.peak,")
        base = constant("den", "fadd fast float %vr.over,")
        numerator = constant("keep", "fdiv fast float")
        self.assertIn("i32 35, float %vr.delta, float 0.000000e+00", ir)
        self.assertEqual(bias, -0.5)
        peaks = (0.0, 0.125, -bias, 1.0, 4.0, 100.0)
        result = [v * numerator / (base + max(0.0, v + bias)) for v in peaks]
        self.assertEqual(tuple(result[:3]), peaks[:3])
        self.assertEqual(result, sorted(result))
        self.assertLess(result[-1], 1.0)


if __name__ == '__main__':
    unittest.main()
