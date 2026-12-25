# open-diag

[日本語](README.japan.md)

A command-line tool that diagnoses the causes of stutter, choppy video and degraded audio on your local PC. It uses [x3mem](https://github.com/aon-co-jp/x3mem) for GPU/CPU information.

## Build

`x3mem` must be checked out next to this repository (`../x3mem`).

```
cargo build --release
```

## Commands

| Command | What it does |
|---|---|
| `open-diag check` | Diagnose once |
| `open-diag watch [sec]` | Diagnose repeatedly (default 10 s, minimum 2 s) |
| `open-diag boost <PID> [--calm]` | Raise the priority of a playback app; `--calm` also lowers other heavy processes by one step |
| `open-diag restore` | Restore the changed priorities |
| `open-diag run -- <cmd>` | Run a command with a raised priority |
| `open-diag noise` | Print a checklist for audio noise |

## Limitations

- Software cannot remove electrical noise and cannot guarantee that no frames are dropped.
- It only changes process priorities. Raising a priority on Linux requires root.
- CPU temperature is unavailable on Windows. Some GPUs (e.g. GT 730) report no temperature or power.
- It does not monitor or repair servers or a VPS.
- Verified on a real Windows PC: `check`, `noise`, `boost` (restores when Enter is pressed), `restore` (with nothing to restore) and `run`. `watch` and `boost --calm` are not verified yet.

## License

Apache-2.0
