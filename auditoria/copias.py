"""Comprobación de contenido con el banco de copia original de Teka."""
import hashlib
import os
import statistics
import subprocess
import tempfile
from pathlib import Path

if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
    raise SystemExit("Solo en el runner desechable")

def hashes(folder):
    result = {}
    for path in folder.iterdir():
        with path.open("rb") as stream:
            result[path.name] = hashlib.file_digest(stream, "sha256").hexdigest()
    return result

for count, size in [(10000, 4096), (1, 268435456)]:
    with tempfile.TemporaryDirectory() as work:
        source = Path(work) / "origen"
        source.mkdir()
        for i in range(count):
            with (source / f"datos-{i}.bin").open("wb") as stream:
                for _ in range(max(1, size // 1048576)):
                    stream.write(os.urandom(min(size, 1048576)))
        expected = hashes(source)
        times = []
        for n in range(5):
            dest = Path(work) / f"destino-{n}"
            env = dict(os.environ, TEKA_BENCH_SRC=str(source), TEKA_BENCH_DST=str(dest))
            log = subprocess.check_output(
                ["cargo", "+1.100.1", "test", "--frozen", "--bin", "Teka", "--",
                 "--ignored", "--exact", "copier::tests::bench_copy", "--nocapture"],
                env=env, text=True, timeout=180)
            times.append(float(log.split("TEKA_BENCH ")[1].split()[0]))
            if expected != hashes(dest) or expected != hashes(source):
                raise RuntimeError("Diferencia entre origen, referencia y copia")
        print("SHA256 OK", count, size, times, "mediana", statistics.median(times))
