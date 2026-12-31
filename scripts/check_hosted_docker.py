"""Real export compatibility smoke ONLY in a disposable GitHub-hosted Linux job.

The shipping product remains offline. No installation, service start, pull,
remote builder, prune or cleanup. The test builds a fixed scratch fixture
inside the runner's own already-running local daemon. Never run it on a user PC.
"""
import argparse
import decimal
import hashlib
import http.client
import json
import os
import pathlib
import re
import shutil
import socket
import stat
import subprocess
import tempfile
import urllib.parse
import uuid

P = pathlib.Path
ROOT = P(__file__).resolve().parents[1]
SOCKET = "/var/run/docker.sock"
LIMIT = 8 * 1024 * 1024
PAYLOAD = 32 * 1024 * 1024


def need(ok, message):
    if not ok:
        raise RuntimeError(message)


def decode(data):
    # Use Python's independent JSON parser, never BuildFootprint's normalizer.
    return json.loads(data)


def count(v):
    if v is None or v == -1:
        return None
    need(isinstance(v, (int, str)) and not isinstance(v, bool), "unexpected metric type")
    n = int(v)
    need(0 <= n <= 2**63 - 1, "unexpected metric range")
    return n


def typed_value(v):
    if v is None:
        return None
    need(isinstance(v, dict), "unexpected typed usage shape")
    return {
        "bytes": count(v.get("TotalSize")),
        "total": count(v.get("TotalCount")),
        "active": count(v.get("ActiveCount")),
    }


def engine_expected(raw):
    typed_keys = {
        "image": "ImageUsage",
        "container": "ContainerUsage",
        "volume": "VolumeUsage",
        "cache": "BuildCacheUsage",
    }
    if any(k in raw for k in typed_keys.values()):
        values = {k: typed_value(raw.get(v)) for k, v in typed_keys.items()}
        values["transitional"] = "LayersSize" in raw or "Images" in raw
        return {"layers_size": None, "images": None, "with_shared": None, "modern": values}
    need("LayersSize" in raw or "Images" in raw, "unsupported real Engine response")
    images = raw.get("Images")
    shared = None
    if images is not None:
        sizes = [count(i.get("SharedSize")) for i in images]
        if all(n is not None for n in sizes):
            shared = sum(n > 0 for n in sizes)
    return {
        "layers_size": count(raw.get("LayersSize")),
        "images": None if images is None else len(images),
        "with_shared": shared,
        "modern": None,
    }


def cli_expected(data):
    rows = list(map(decode, data.splitlines()))
    images = [v for v in rows if v["Type"] == "Images"]
    need(len(images) == 1, "real Docker CLI produced no unique Images row")
    raw = images[0]
    m = re.fullmatch(r"([0-9]+(?:\.[0-9]+)?)\s*(B|kB|KB|MB|GB|TB|PB)", raw["Size"].strip())
    need(m is not None, "unsupported real Docker CLI size units")
    prefix = {"B": 0, "kB": 1, "KB": 1, "MB": 2, "GB": 3, "TB": 4, "PB": 5}[m[2]]
    return {
        "cli_approx_bytes": int(decimal.Decimal(m[1]) * 1000**prefix),
        "images": count(raw.get("TotalCount")),
        "layers_size": None,
        "with_shared": None,
        "modern": None,
    }


def buildx_size(raw):
    if isinstance(raw, str) and not (raw.isascii() and raw.isdigit()):
        m = re.fullmatch(r"([0-9]+(?:\.[0-9]+)?)\s*(B|kB|KB|MB|GB|TB|PB)", raw.strip())
        need(m is not None, "unsupported real Buildx size units")
        prefix = {"B": 0, "kB": 1, "KB": 1, "MB": 2, "GB": 3, "TB": 4, "PB": 5}[m[2]]
        value = int(decimal.Decimal(m[1]) * 1000**prefix)
        need(0 <= value <= 2**63 - 1, "real Buildx size out of range")
        return value, True
    value = count(raw)
    need(value is not None, "missing real Buildx size")
    return value, False


def buildx_expected(data):
    rows = list(map(decode, data.splitlines()))
    need(len({r["ID"] for r in rows}) == len(rows), "ambiguous real Buildx records")
    need(all(isinstance(r["Shared"], bool) for r in rows), "real Buildx Shared flag unavailable")
    measured = [(buildx_size(r["Size"]), r["Shared"]) for r in rows]
    return {
        "private_bytes": sum(size for (size, _), shared in measured if not shared),
        "shared_bytes": sum(size for (size, _), shared in measured if shared),
        "records": len(rows),
        "rounded": any(rounded for (_, rounded), _ in measured),
    }


def equal_fields(got, expected):
    # Only selected counters may enter logs, never raw Engine/Buildx responses.
    for name, want in expected.items():
        need(got.get(name) == want, f"independent normalization mismatch: {name}")


class LocalHTTP(http.client.HTTPConnection):
    def connect(self):
        # HTTP framing over this one Unix socket; never resolve a host or open TCP.
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.settimeout(30)
        self.sock.connect(SOCKET)


def api(path):
    c = LocalHTTP("localhost", timeout=30)
    try:
        c.request("GET", path, headers={"Accept": "application/json"})
        r = c.getresponse()
        need(r.status == 200, f"local Engine returned HTTP {r.status} for a test query")
        b = r.read(LIMIT + 1)
        need(len(b) <= LIMIT, "local Engine export exceeds offline import size limit")
        return b
    finally:
        c.close()


def minor(v):
    m = re.fullmatch(r"1\.(\d+)", v)
    need(m is not None, "unsupported daemon API version")
    return int(m[1])


def allowed_runner():
    return (
        os.name == "posix"
        and os.environ.get("GITHUB_ACTIONS") == "true"
        and os.environ.get("RUNNER_ENVIRONMENT") == "github-hosted"
        and os.environ.get("RUNNER_OS") == "Linux"
    )


def command(args, cwd, env, timeout=45, expected_success=True):
    # Bound reads, enforce a timeout, do not print opaque command stdout/stderr.
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        r = subprocess.run(args, cwd=cwd, env=env, stdout=out, stderr=err, timeout=timeout)
        need((r.returncode == 0) == expected_success, f"bounded test subcommand returned {r.returncode}")
        need(out.tell() <= LIMIT and err.tell() <= LIMIT, "test command output exceeded limit")
        out.seek(0)
        return out.read()


def hosted(exe):
    # This is a deliberate operational guard for the smoke, not authentication.
    need(allowed_runner(), "refused: actual Docker test requires GitHub-hosted Linux")
    need(P(SOCKET).resolve() in {P("/run/docker.sock"), P(SOCKET)}, "nonstandard Docker socket")
    need(stat.S_ISSOCK(os.stat(SOCKET).st_mode), "preinstalled local Docker socket unavailable")
    docker = shutil.which("docker")
    need(docker is not None, "preinstalled Docker CLI unavailable")
    version = decode(api("/version"))
    need(version.get("Os") == "linux", "local daemon is not Linux")
    low, high = minor(version["MinAPIVersion"]), minor(version["ApiVersion"])
    # Test only explicitly supported API contracts, not an undocumented future shape.
    versions = sorted({v for v in (47, 52, min(high, 57)) if low <= v <= high and 47 <= v <= 57})
    need(versions, "hosted daemon has no supported API version (1.47 through 1.57)")
    need(exe.is_file(), "compile the offline importer before running this smoke")
    with tempfile.TemporaryDirectory(prefix="buildfootprint-hosted-fixture-") as temp:
        d = P(temp)
        home = d / "home"
        cfg = d / "cli-config"
        ctx = d / "context"
        for folder in (home, cfg, ctx):
            folder.mkdir()
        (cfg / "config.json").write_text("{}", encoding="utf8")
        # Fresh, deliberately minimal CLI environment: ignore caller context,
        # builder, config, TLS, proxy, API version and credential overrides.
        env = {
            "HOME": str(home),
            "PATH": os.environ["PATH"],
            "LANG": "C.UTF-8",
            "DOCKER_CONFIG": str(cfg),
            "BUILDX_CONFIG": str(cfg / "buildx"),
            "BUILDKIT_PROGRESS": "plain",
        }
        prefix = [docker, "--config", str(cfg), "--host", f"unix://{SOCKET}"]
        cli = lambda args, timeout=45: command(prefix + args, d, env, timeout)
        client = lambda args, expected_success=True: command(
            [str(exe), *map(str, args)], d, env, expected_success=expected_success
        )
        inspection = cli(["buildx", "inspect", "default"]).decode("utf8")
        need(re.search(r"(?m)^Driver:\s+docker\s*$", inspection) is not None, "not the local docker driver")
        endpoints = re.findall(r"(?m)^\s*Endpoint:\s+(\S+)\s*$", inspection)
        statuses = re.findall(r"(?m)^\s*Status:\s+(\S+)\s*$", inspection)
        need(
            endpoints in (["default"], [f"unix://{SOCKET}"], ["unix:///run/docker.sock"])
            and statuses == ["running"],
            "expected one already-running local default builder node",
        )

        def capture(phase, require_cache=False):
            for v in versions:
                name = d / f"{phase}-engine-{v}.json"
                raw = api(f"/v1.{v}/system/df")
                name.write_bytes(raw)
                oracle = engine_expected(decode(raw))
                try:
                    got = decode(client(["engine-import", "--input", name, "--engine-id", "hosted",
                                         "--engine-api", f"1.{v}", "--engine-store", "unknown"]))
                except RuntimeError as exc:
                    raise RuntimeError(f"real Engine {phase} API 1.{v}: {exc}") from None
                equal_fields(got, oracle)
                # Print only schema version and aggregate counters, never raw names/IDs.
                print(f"PASS {phase}: real Engine API 1.{v} independent field normalization")
            data = cli(["system", "df", "--format", "{{json .}}"])
            name = d / f"{phase}-cli.jsonl"
            name.write_bytes(data)
            got = decode(client(["engine-import", "--input", name, "--engine-id", "hosted",
                                 "--engine-api", "cli", "--engine-store", "unknown"]))
            equal_fields(got, cli_expected(data))
            print(f"PASS {phase}: real rounded Docker CLI image summary")
            data = cli(["buildx", "du", "--builder", "default", "--format=json"])
            name = d / f"{phase}-buildx.jsonl"
            name.write_bytes(data)
            if not data.strip():
                need(not require_cache, "scratch build produced no observable Buildx records")
                client(["buildx-import", "--input", name, "--builder-id", "default"], expected_success=False)
                print(f"PASS {phase}: genuinely empty Buildx export is correctly refused")
            else:
                got = decode(client(["buildx-import", "--input", name, "--builder-id", "default"]))
                equal_fields(got, buildx_expected(data))
                need(got["records"] > 0, "real Buildx record count unexpectedly zero")
                print(f"PASS {phase}: real Buildx record normalization ({got['records']} records)")

        capture("before")
        seed = uuid.uuid4().hex
        tag = f"buildfootprint-fixture:ci-{seed}"
        (ctx / "Dockerfile").write_text("FROM scratch\nCOPY payload.bin /payload.bin\n", encoding="ascii")
        (ctx / "payload.bin").write_bytes(hashlib.shake_256(seed.encode("ascii")).digest(PAYLOAD))
        # No RUN, external Dockerfile frontend, base image, remote input,
        # build arg/secret, attestation generator, registry push, or cleanup.
        cli(["buildx", "build", "--builder", "default", "--pull=false", "--network", "none",
             "--provenance=false", "--sbom=false", "--load", "--tag", tag, str(ctx)], timeout=120)
        image = decode(api(f"/v1.{max(versions)}/images/{urllib.parse.quote(tag, safe='')}/json"))
        need(image.get("Id") and isinstance(image.get("Size"), int) and image["Size"] > 0,
             "scratch fixture image did not load in local daemon")
        capture("after", require_cache=True)
        print(f"PASS hosted real Docker smoke: {PAYLOAD} source bytes, live local export compatibility")
        print("No equality asserted between image size, cache size and host disk usage; no cleanup issued.")


def self_test():
    # Pure fixture test for the independent oracle; no socket/process interaction.
    classic = engine_expected(decode((ROOT / "examples/engine.json").read_bytes()))
    need(classic["layers_size"] == 314572800 and classic["with_shared"] == 2, "legacy oracle")
    typed = engine_expected(decode((ROOT / "examples/engine-modern.json").read_bytes()))
    need(typed["modern"]["image"]["bytes"] == 400000000 and typed["modern"]["volume"] is None, "typed oracle")
    transition = engine_expected(decode((ROOT / "examples/engine-transition.json").read_bytes()))
    need(transition["modern"]["transitional"] and transition["modern"]["cache"]["bytes"] is None,
         "transition oracle")
    expected = cli_expected((ROOT / "examples/engine-summary.jsonl").read_bytes())
    need(expected["cli_approx_bytes"] == 314600000, "independent Decimal rounding oracle")
    expected = buildx_expected((ROOT / "examples/buildx.jsonl").read_bytes())
    need(expected == {"private_bytes": 104857600, "shared_bytes": 31457280, "records": 2, "rounded": False}, "Buildx oracle")
    need(buildx_expected(b'{"ID":"a","Size":"33.55MB","Shared":false}\n{"ID":"b","Size":"12.5kB","Shared":true}') == {"private_bytes":33550000,"shared_bytes":12500,"records":2,"rounded":True}, "rounded Buildx oracle")
    print("PASS independent export oracles on synthetic fixtures (NOT real Docker validation)")


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    mode = p.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true")
    mode.add_argument("--run-hosted", action="store_true")
    p.add_argument("--exe", type=P, default=ROOT / "target/release/buildfootprint")
    a = p.parse_args()
    if a.self_test:
        self_test()
    else:
        try:
            hosted(a.exe.resolve())
        except (RuntimeError, OSError, ValueError, subprocess.SubprocessError, KeyError) as e:
            # No raw captures or command logs on failure; the condition remains visible.
            raise SystemExit(f"FAIL hosted Docker compatibility gate: {type(e).__name__}: {e}")
