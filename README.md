# osc-ident

[![CI](https://github.com/OpenServoCore/osc-ident/actions/workflows/ci.yml/badge.svg)](https://github.com/OpenServoCore/osc-ident/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

osc-ident is the identification, calibration and tuning tool for [OpenServoCore](https://github.com/OpenServoCore) servos.

A smart servo runs its control loops on constants: the position sensor's calibration, the motor's resistance, inductance and back-EMF, the friction, the inertia, the limits and the loop gains. Each servo model and each single servo needs its own values. osc-ident measures the servo over the bus. It computes the constant set of the servo by fixed rules from the measurements, the servo's profile and a tuning policy. Then it installs the set on the servo, with checks, a backup and a way back.

## Highlights

- One command runs every measurement step, computes the set, settles the speed gain with a closed-loop check and checks the final set on the servo.
- Every step's results are kept as files in a run folder, and `osc-ident gather` and `osc-ident rules` compute the set again from them with no servo attached.
- Installs a set only through a checked path. Every write is read back, the stored state is backed up before a save, and `osc-ident restore` puts the backup back.
- Runs from the command line, and in the browser through [osc-ident-web](https://github.com/OpenServoCore/osc-ident-web).
- The measurement steps that drive the motor are for servos with metal gears only.

## Getting started

osc-ident needs an osc-adapter on a USB port (a WCH-LinkE with the [osc-adapter-ch32](https://github.com/OpenServoCore/osc-adapter-ch32) firmware) and a servo with metal gears and OpenServoCore firmware on its bus. The servo's output must be free to turn between its end stops, with no load on it. Some steps press the shaft against the end stops.

Install the `osc-ident` command with nightly Rust:

```sh
cargo +nightly install --git https://github.com/OpenServoCore/osc-ident osc-ident
```

The tool reads two files that describe the servo and the run. These are a servo profile and a tuning policy. [`testdata/mg90-d/profile.json`](testdata/mg90-d/profile.json) is a profile of an MG90 servo, and [`testdata/mg90-d/default-policy.json`](testdata/mg90-d/default-policy.json) is the default policy. Download copies of them from this repository, and save them as `profile.json` and `policy.json`. The examples below work on the servo with id 1. [osc-bus](https://github.com/OpenServoCore/osc-bus) lists the ids on a bus with `osc-bus discover`.

```sh
# What the run will do on servo 1, with its numbers. Reads only.
osc-ident --id 1 plan --profile profile.json --policy policy.json

# The whole identification, into runs/<servo uid>/<UTC time>/. Never saves.
osc-ident --id 1 run --profile profile.json --policy policy.json --out runs

# Back up the stored state, then install the final set, check it and save it on the servo.
# A saved set outlasts a reboot.
osc-ident --id 1 save --set runs/<servo uid>/<UTC time>/final/set.json
```

`osc-ident --help` lists every command, and `osc-ident <command> --help` describes one.

### In the browser

[osc-ident-web](https://github.com/OpenServoCore/osc-ident-web) runs the same identification in a browser over WebUSB. It builds the npm package `@openservocore/client-ident`, which the run screen of the [osc-web](https://github.com/OpenServoCore/osc-web) app is built on.

## Crates

| Crate | Folder | What it is |
|-------|--------|------------|
| `osc-ident` | `.` | The library: the steps, the fits, the rules that turn a run into a constant set, the set file and the path that installs it. It does no I/O of its own, and it builds for `wasm32`. Also the `osc-ident` command line tool, in `src/bin/osc-ident/`. |
| `osc-ident-config` | `config/` | The servo profile and tuning policy files: their versions, checks, migration and resolution into the values the rules read. It also builds for `wasm32`. |

A crate that uses the library without the command line tool turns the default features off:

```toml
osc-ident = { git = "https://github.com/OpenServoCore/osc-ident", branch = "main", default-features = false }
```

## Feature flags

| Crate | Feature | Default | What it turns on |
|-------|---------|---------|------------------|
| `osc-ident` | `cli` | yes | The `osc-ident` command: its argument parser, the Ctrl-C handler and the native USB backend of osc-client. |
| `osc-ident-config` | `json` | no | Reading a file's text: the version probe and the parse. |
| `osc-ident-config` | `tsify` | no | TypeScript declarations of the file types, for the exports of `osc-client-web`. |

## Concepts

**The config files.** The servo profile (`osc.servo-profile/1`) describes the servo model. It holds the values of the maker's data sheet, the gear class and ratio, the travel, the motor's brushes and rotor segments, and the winding's heat model. The tuning policy (`osc.tuning-policy/1`) says how to run the servo. It holds the run voltage, the protection limits, and the shares of the stall current and the no-load speed that the servo may use. The tool also reads the older version 0 files. These are a `nameplate.json` with a `thermal.json` beside it, and a `policy.json`. The tool has no built-in policy.

**More than one adapter.** The tool uses the first adapter that it finds. On a computer with more than one adapter, `--adapter <serial>` picks the adapter by its USB serial number. `osc-bus adapters` lists the adapters with their serial numbers.

**What touches the servo.** `rules` and `gather` work on files only. `check`, `plan` and `table` only read from the servo. `install`, `save` and `restore` write with the torque off and never drive the motor. The `step` commands, `tune` and `run` drive the motor.

**The run folder.** Each run writes to its own folder, `<out>/<servo uid>/<UTC time>/`. It holds each step's results, the gathered inputs in `inputs/`, the speed gain tries in `tune/` and the final set and its check in `final/`. Ctrl-C stops a step between two measurements. `run --resume <folder>` continues a stopped run from its first step that was not accepted.

**Volatile until saved.** `run` and `install` change the servo's RAM only, and a reboot undoes them. `save` backs up the stored state into a run folder, installs the set, checks it, saves it, reboots the servo and reads it back. `restore --from <run folder>/backup/stored.json` puts a backed-up state back, in RAM only.

**The user judges the numbers.** The tool reports each measurement, each calculation and its spread. A step stops only for a hazard or when it has no result to give. The hazards are a reading of the position sensor or of a voltage tap at the end of the converter's range, and a shaft that moves when it must be still. A fault, a drive that the firmware refuses, a move in the wrong direction and a blocked move are also hazards. An install applies every change in the set with no further check. The tool prints each change.

## Further reading

- API documentation of the library crates: `cargo doc --open --no-default-features -p osc-ident -p osc-ident-config`.
- [osc-client](https://github.com/OpenServoCore/osc-client): the host library that osc-ident drives the bus with.
- [osc-bus](https://github.com/OpenServoCore/osc-bus): the tool for the other bus jobs, such as ids, bus rates and firmware updates.
- [Control theory](https://github.com/OpenServoCore/osc-servo-core/blob/main/docs/control-theory.md): the servo's control loops, which the constant set feeds.
- [Testing](https://github.com/OpenServoCore/osc-integration/blob/main/docs/testing.md): how the identification is tested, against recorded runs and a simulated servo.

## Contributing

There is no separate contributing guide. CI runs these checks on every pull request, with nightly Rust and the `wasm32-unknown-unknown` target. None of them needs hardware.

- `cargo fmt --all -- --check`.
- For each crate, `cargo clippy` with `-D warnings` and `cargo test`. For `osc-ident`, clippy also runs with `--no-default-features`, the library alone. The tests of `osc-ident` run against recorded runs in `testdata` and against a simulated servo.
- `cargo build --target wasm32-unknown-unknown` for the `osc-ident` library (`--lib --no-default-features`) and for `osc-ident-config`.

## License

osc-ident is licensed under either the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT) at your option.
