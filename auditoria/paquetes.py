"""Python 3.11+. Descarga opcional y comprobación local sin extraer ni ejecutar."""
import concurrent.futures, hashlib, sys, tarfile, time, tomllib, urllib.request
from pathlib import Path

root = Path(__file__).resolve().parents[1]
cache = root / "target" / "crates"
cache.mkdir(parents=True, exist_ok=True)
packages = tomllib.loads((root / "teka/Cargo.lock").read_text("utf8"))["package"]
winit = "a6755fa58a9f8350bd1e472d4c3fcc25f824ec358933bba33306d0b63df5978d"

def verify(p):
    name, version = p["name"], p["version"]
    path = cache / f"{name}-{version}.crate"
    if not path.exists() and "--download" in sys.argv:
        for attempt in range(3):
            try:
                url = f"https://static.crates.io/crates/{name}/{path.name}"
                with urllib.request.urlopen(url, timeout=30) as reply:
                    data = reply.read()
                if hashlib.sha256(data).hexdigest() != p["checksum"]:
                    return path.name + " HASH"
                path.write_bytes(data)
                break
            except OSError:
                time.sleep(2**attempt)
    if not path.exists() or hashlib.sha256(path.read_bytes()).hexdigest() != p["checksum"]:
        return path.name + " sin verificar"

if __name__ == "__main__":
    registry = [p for p in packages if "source" in p]
    with concurrent.futures.ThreadPoolExecutor(5) as pool:
        errors = list(filter(None, pool.map(verify, registry)))
    print("SHA256", len(registry)-len(errors), "/", len(registry), errors)
    path = root / "target/winit.crate"
    if hashlib.sha256(path.read_bytes()).hexdigest() != winit:
        sys.exit("winit: checksum incorrecto")
    vendor = root / "teka/vendor/winit"
    local = {f.relative_to(vendor).as_posix(): f.read_bytes() for f in vendor.rglob("*") if f.is_file()}
    with tarfile.open(path) as t:
        orig = {m.name.split("/", 1)[1]: t.extractfile(m).read() for m in t if m.isfile()}
    change = [n for n in sorted(local.keys() & orig.keys()) if local[n].replace(b"\r\n", b"\n") != orig[n].replace(b"\r\n", b"\n")]
    print("winit oficiales, locales, omitidos, nuevos, modificados", len(orig), len(local), len(orig.keys()-local.keys()), sorted(local.keys()-orig.keys()), change)
    if errors or change != ["src/platform_impl/windows/event_loop.rs"] or local.keys()-orig.keys() != {"TEKA-PATCH.md"}:
        sys.exit(1)
