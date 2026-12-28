# Runner

Measures finished apps on a Mac as `../SPEC.md` says. It needs only the Mac's own `python3`.

```sh
python3 runner.py apps.json results/            # the whole matrix, five runs of each case
python3 runner.py apps.json results/ --runs 1   # one run of each case
python3 -m unittest                             # the tests, which also need swiftc
```

`apps.json` is a list; paths are relative to it, and `arguments` may be left out when they are these:
`[{"name": "A", "program": "A.app/Contents/MacOS/a", "bundle": "A.app", "arguments": ["--rows", "{rows}", "--run", "{run}", "--table", "{table}"]}]`

`results/` gets `raw.tsv` with every run, `summary.md` and `stderr.txt`. Exit code 1 means that a run failed. Processor time and memory cover the app, its children and the helpers the system starts for it, but not the window server.
The peak is the largest sum over all processes, read every 0.1 s. `peak_bytes_each` in `raw.tsv` adds each process's own peak.
