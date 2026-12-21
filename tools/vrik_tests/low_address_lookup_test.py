"""Run the current Rust scene-chain lookup against protected Windows pages."""
from pathlib import Path
import subprocess


def main() -> None:
    # Use the real lookup and SEH adapter. The old C++ chain was removed when
    # the animation lookup moved to cvr-ffi. Its low-address policy also changed.
    test = "anim_lookup::tests::scene_chain_validates_addresses_type_and_access"
    rust = Path(__file__).resolve().parents[2] / "rust"
    result = subprocess.run(
        ["cargo", "test", "--locked", "-p", "cvr-ffi", "--features", "plugin,vrik",
         "--lib", test, "--", "--exact"],
        cwd=rust, stdout=subprocess.PIPE, text=True,
    )
    print(result.stdout, end="")
    result.check_returncode()
    if f"test {test} ... ok" not in result.stdout:
        raise RuntimeError("The Windows animation lookup test did not run")


if __name__ == "__main__":
    main()
