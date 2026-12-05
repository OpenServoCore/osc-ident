# Changelog

## 0.1.0 (unreleased)

The first release.

- `osc-ident`, the command line tool: `rules`, `check`, `table`, `install`, `save`, `restore`, `plan`, `step`, `gather`, `tune` and `run`, with `run --resume` for a stopped run.
- The measurement steps: `rest`, `probe`, `stops`, `table`, `window` and `spins`, and the closed-loop `verify` and `cruise` on an installed set. The steps that drive the motor are for metal gear trains.
- `osc-measure`: the steps, the fits, the rules that turn measured inputs, the servo profile, the board facts and a policy into a constant set, the set file, the install path with its backup and readback, and the whole run. It does no I/O of its own and builds for `wasm32`.
- `osc-ident-inputs`: the servo profile (`osc.servo-profile/1`) and the tuning policy (`osc.tuning-policy/1`), the migration of version 0 files, their checks and their resolution into the values the rules read. Features `json` and `tsify`.
- `osc-client-web-ident`: the run in the browser over WebUSB, in a dedicated worker (`worker.js`, driven by `host.js`), built as the npm package `@openservocore/client-ident`. The run's files are handed to the page as they are written. Its `fake` feature, on by default, runs against one simulated servo.
