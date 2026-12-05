# osc-ident

The identification, calibration and tuning tool for OpenServoCore servos. It measures a servo over the bus, turns the measured inputs, the servo's profile, the board and a tuning policy into the servo's constant set by rules, and installs the set by a checked path that saves and can restore it.

The repository holds four crates:

- `measure/` (`osc-measure`), the identification run and the rules, sans io. It compiles to wasm for the browser.
- `inputs/` (`osc-ident-inputs`), the user's input files: the servo profile and the tuning policy, their versions, checks and resolution.
- `cli/` (`osc-ident-cli`), the `osc-ident` command line tool.
- `web-ident/` (`osc-client-web-ident`), the identification run in the browser over WebUSB, published to npm as `@openservocore/client-ident`. It builds with `wasm-pack build --target web --out-dir pkg` in `web-ident/`.

## Getting started

```sh
cargo install --git https://github.com/OpenServoCore/osc-ident osc-ident-cli
osc-ident --help
```

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
