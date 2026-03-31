# pi_estimate

Live `pi` estimation demo in Rust using Archimedes' polygon method.

The app opens a live plot with:
- a blue unit circle
- a red inscribed regular polygon
- live stats (`n`, estimate, bounds, absolute error)

As `n` increases, the polygon corners get less visible and the estimate converges to `pi`.

## Run

```bash
cargo run
```

At startup, answer:
- `Target error epsilon [1e-6]:`
- `Starting polygon sides [6]:`
- `Frame delay (ms) [120]:`

Good test presets:
- Quick run: `epsilon=1e-4`, `sides=6`, `delay=80`
- Balanced run: `epsilon=1e-6`, `sides=6`, `delay=120`
- Long/high accuracy: `epsilon=1e-10`, `sides=6`, `delay=60`

Stop early with `Esc` or by closing the window.

## Tests

```bash
cargo test
```

Includes:
- convergence checks
- Archimedes lower/upper bound checks
- input validation checks

## Screenshots

`n = 6`

![n=6](assets/screenshots/step_01_hexagon.png)

`n = 96`

![n=96](assets/screenshots/step_02_96_sides.png)

`n = 1536`

![n=1536](assets/screenshots/step_03_1536_sides.png)
