"""Exercise an extracted development package on Windows with synthetic data."""
from pathlib import Path
import hashlib
import json
import subprocess
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
ARTIFACTS = ROOT / "evidence/artifacts"


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def run(exe, *args, marker=None, reject=False):
    result = subprocess.run([exe, *args], cwd=exe.parent, capture_output=True,
                            encoding="utf-8", errors="replace", timeout=60)
    require(result.returncode == (1 if reject else 0),
            f"{args[0]} exited {result.returncode}: {result.stderr[:512]}")
    output = result.stderr if reject else result.stdout
    require(marker in output, f"{args[0]} missing {marker}: {output[:512]}")
    print(output.strip(), flush=True)
    return output


def main():
    report = json.loads((ARTIFACTS / "opensequoia-build.json").read_text(encoding="utf-8"))
    archive = Path(report["archive"])
    require(hashlib.sha256(archive.read_bytes()).hexdigest() == report["zip_sha256"],
            "package hash mismatch")
    with tempfile.TemporaryDirectory(prefix="reading-", dir=ROOT / "target") as directory:
        with zipfile.ZipFile(archive) as bundle:
            require(bundle.namelist() == ["opensequoia.exe", "LICENSE", "README.md",
                                          "THIRD_PARTY_NOTICES.txt"], "unexpected payload")
            bundle.extractall(directory)
        exe = Path(directory) / "opensequoia.exe"
        require(hashlib.sha256(exe.read_bytes()).hexdigest() == report["executable_sha256"],
                "executable hash mismatch")
        run(exe, "--version", marker=f"OpenSequoia {report['version']}")
        run(exe, "--inspect", marker="unsupported_css=0")
        run(exe, "--inspect", "https://example.invalid/", marker="only local", reject=True)
        run(exe, "--process-smoke", marker="PROCESS_SMOKE_OK")
        run(exe, "--session-smoke", marker="SESSION_SMOKE_OK")
        fixture = exe.parent / "reading sample.html"
        fixture.write_text("<!doctype html><p>" + "oak " * 60000 + "</p>", encoding="utf-8")
        output = run(exe, "--measure-tabs", fixture.name, marker="TAB_MEASURE_OK")
        values = dict(item.split("=") for item in output.split()[1:])
        require(int(values["tabs"]) == 32 and 0 < int(values["resident_layouts"]) < 32
                and 0 < int(values["retained_layout_bytes"]) <= 8 * 1024 * 1024
                < int(values["all_layout_bytes"]) and values["first_rebuilt"] == "true",
                "heavy fixture did not exercise eviction and recovery")
        run(exe, "--smoke-test", marker="WINDOW_SMOKE_OK")
        run(exe, "--smoke-test", str(ROOT / "fixtures/background.html"), marker="WINDOW_SMOKE_OK")
        run(exe, "--app-smoke", marker="APP_SMOKE_OK")
    print("PAYLOAD_OK")


if __name__ == "__main__":
    main()
